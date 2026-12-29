# Build log

What was built, how it was checked, and how to undo it. Newest first. The rules are in [.claude/build-rules.md](../.claude/build-rules.md).

To undo a whole entry, on a new branch from `develop`: `git revert -m 1 <merge commit>`.

## Checks on GitHub, and Section 1 on main, 28 December 2026

**Branch** `chore/github-workflow`. The owner asked for a GitHub workflow, and for everything so far to be brought to the real `main`. That was one approval: `main` stays the owner's, and later sections stop at `develop`.

**What changed**
- `.github/workflows/checks.yml`, new: four jobs side by side on a clean Windows machine, for every pull request into `develop` or `main`, after each merge, and every Monday. One runs `build`, `check` and `test`, the others `test:e2e`, `tauri build` and `audit`.
- `.claude/build-rules.md`: a pull request is merged only when all four jobs are green.
- `main` gets everything from `develop`, through a pull request. The old app leaves `main` with it. It stays in the history, at `b30335b`.

**Not on GitHub: the 26 tests in the real window**
- They reach the page through a port that WebView2 opens on request. GitHub runs everything as administrator, and WebView2 then ignores that request, as [Microsoft writes](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/security).
- Tried on the throwaway branch `ci/diagnose-window`: normal rights for the app with `runas` and with a lower integrity level, and GitHub's normal desktop. None helped. On the invisible desktop, no window could be made there at all.
- What did open the port is a policy for the whole machine. The tests would have to write it before each start, so that was left out. They still run on the PC.

**Decided for the owner**
- The jobs have no secret, may only read, and never reach a real Canvas. The installer is built, but not run or published, because it isn't signed.
- Nothing on GitHub blocks a merge while a job is red. That is a setting of the repository, so it is the owner's to switch on.

**To undo:** `git revert -m 1 <merge commit>`, for `main` and for `develop` alike.

## Section 1: Foundation and Canvas connection, 28 December 2026

**Branch** `feat/01-canvas-connection`, tag `section-01`, merge commit `984cc8e`. The app itself: a window, a tray icon, its data, backups, access for the phone, and Canvas. It was built and tested against a made-up Canvas only. **The real one has never been asked**, and the installer was built but never run.

**What changed**

| Area | Files |
|---|---|
| Engine | `crates/engine/`, new: data for each owner, secrets, log, jobs, phone access, backup, restore, export, "Delete everything", and all of `canvas/` |
| Rules | `crates/rules/`, new: pure decisions, such as when to sync and what the connection's state is |
| App | `src-tauri/`, new: window with its own title bar, tray, start with Windows, installer |
| Screens | `src/web/`, new: Connect Canvas, Choose courses, Courses, Settings. `styles.css`, `screens.css`, `DESIGN.md` and `docs/design/states.html` extended |
| Tests | `tests/`, new: engine, rules, architecture, e2e in a hidden Edge, the real window on an invisible desktop, a made-up Canvas |
| Tools | `package.json`, `Cargo.toml`, both lock files, `scripts/`, and settings of the checks, new |
| Documents | `docs/results/01-results.md`, new: your 20 steps. Plans 00, 01, 02, 03 and 05, `SHARED.md` and `PRODUCT.md` corrected where building showed them wrong |

Nothing was deleted.

**Checked**, all on the last state of the code

| Command | Result |
|---|---|
| `npm run check` | clean: types, format, lint, generated types |
| `npm test` | 443 passed, 0 failed, 0 ignored: 362 of the engine from outside, 30 of the rules, 10 of the architecture, 41 small ones beside the code |
| `npm run build` | works |
| `npm run test:e2e` | 106 passed, in a hidden Edge |
| `npm run test:window` | 26 passed, in the real window on an invisible desktop |
| `npm run audit` | no known hole, all licenses allowed |
| `npm run tauri build` | an installer of 4.74 MiB, built and never run. The routes for tests are not in it |

- Every group of tasks was reviewed by a second agent, for security too, and its serious findings were fixed and looked at again. Then a fresh agent read the whole branch (nothing critical, two important points), and another one judged the screens (eight small points). All of these are fixed.
- The screens, light and dark, at 1376, 1280, 1100, 1000, 720, 390 and 320 px, with long names, 60 changes and 300 files: no sideways scrolling.
- Each push was searched for names, tokens and personal paths: nothing found.

**Not checked**
- Anything against a real Canvas: field names, certificates, refusals, how it answers for blocked pages.
- Installing, updating and uninstalling. Starting after sign-in. The real Windows store for passwords. Real sleep.
- A real phone and Tailscale. A screen reader. Dragging the window to an edge with the mouse. How the tray menu looks.
- A disk that is really full, a power cut, cloud and USB drives, what the internet mark does in Explorer and Office.
- The private-words check was not run: its file doesn't exist. Only made-up data was used.

**Decided for the owner**
- The app keeps its own title bar. It held in the tests, so Windows' own didn't have to come back.
- After a restore, phone access is off, no login is allowed any more, and the second backup folder stays as it is today: these belong to the PC, not to the backup.
- Two PCs with the same second backup folder delete each other's old backups. The field warns, the app doesn't stop it.
- Phone access allows one login at one address. A second one replaces the first.
- A Canvas token is stored together with its school's address, so a changed backup can't send it elsewhere. If the address changes, you type it again. The app doesn't say which one it had.
- Copies of course files that you save survive "Delete everything", because you may have worked in them. The page says so before.
- "Synced" tells the age of the oldest data, not of the last try. "Sync now" reads everything.
- A changed score says only "score changed". Scores come in Section 9.
- The Courses screen stood in the design but in no task. It was built here.
- Start with Windows is a few lines of our own instead of a plugin.
- The app refuses to keep its data inside a git folder, so that it can't be published by mistake.
- The reviews ran on Opus, not on the strongest model, because that one asked for paid credits.

**Known, and left for now** (none loses data)
- A list of closed files can be up to a day older than "Synced" says.
- A file read that is cut off after 15 minutes starts again from the beginning.
- A text that a professor empties can stay visible, if Canvas answers with nothing instead of an empty text.
- When Canvas is busy, that kind of data waits 30 to 60 minutes.
- An opening date at midnight can be read as a day later. To be cured before Section 3 shows such dates.
- When the disk is completely full, even the note about it may not be stored. Then only the age beside "Synced" shows that something is wrong.
- With a very large semester, the Courses page loads more than it shows. To be cured when it feels slow.
- After "Delete everything" without the backups, a backup folder that was renamed by hand and can't be read stays, without a word.
- One file at a time is downloaded. Section 2 has to know this when it reads many (02c).
- For Section 11: a login that was renewed while the answer got lost was not tried.

**Small points, also open**
- Backup and restore: if `data` is a link to another folder, damaged data behind it isn't named. The reason of a failed restore is lost if the app is stopped again right after it. If the database couldn't be read at a restore, "Start with Windows" comes back on.
- Settings: the fields can still be changed while it says "Deleting...". "Missing logins" doesn't name a token that belongs to another address, but the Canvas row does.
- App: [Quit] can still let a job begin at the very last moment, which may be cut off. An empty folder `io.github.project-com.desktop` appears in `%LOCALAPPDATA%`. When a page changes, the old data can show for one frame.
- Canvas: a course whose only linked file always fails is asked in full at every sync. A link to a folder with a preview isn't found as a file. Past midnight, a wrong expiry day empties the token field. After a clock that was ahead, one sync can come late. A chosen course that was never read counts in "Synced" up to a minute late. Two requests can overlap for a moment while a new token is checked. A login refused during a download shows everywhere only at the next sync.
- Not tried: a long error message above "Save courses" on a narrow phone.

**What a different result of Section 0 would change**
- Other field names: `canvas/map_records.rs` and the made-up Canvas.
- Files that can't be read while the Files page is hidden: the step that collects file ids goes.
- Another answer for blocked pages: only the examples of the made-up Canvas.
- The school doesn't allow it: the app stays off Canvas. Section 2's calendar link and uploads use the same way in.

**Open for the owner**
- Decision 1: may the app use your own Canvas account?
- The 20 steps in [01-results.md](results/01-results.md), in that order.
- Folders `study-app-*` and `launcher-*` in your temp folder hold made-up data from tests. They may go.
- During the work, an early version wrote a made-up backup to `C:\study-app-backups`. It was deleted at once, and the app now refuses the odd way of writing a path (`\\?\C:\`) that led there.

## The approved look: Skyline, 27 December 2026

**Branch** `feat/skyline-design`. No app code: the look as real stylesheets, and the documents that later chats build every screen from. The owner approved it from pictures: "yes I approve Skyline, replace the old design files".

**What changed**

| Area | Files |
|---|---|
| Stylesheets and font | `src/web/core/styles.css` rewritten, `src/web/core/screens.css` new. Geist (open license) replaces Figtree: `geist-latin.woff2` and `geist-latin-ext.woff2` new, both `figtree-*.woff2` deleted, `OFL.txt` replaced |
| Pages to look at | `docs/design/`: `today.html` and `states.html` replaced, `calendar.html`, `course.html`, `study.html` and `chat.html` new |
| Design documents | `DESIGN.md`, `.impeccable/design.json`, `.impeccable/surfaces/docs-design-today-html.md` rewritten |
| Rules and plans | `CLAUDE.md`, `.claude/build-rules.md`, `PRODUCT.md`, `docs/PRD.md`, `docs/plans/README.md`, `SHARED.md` (A9, rules 9 and 12, decisions), plans 01 and 03: screens no longer wait |

**Checked**
- 84 views in Edge: six pages, light and dark, seven widths from 1376 to 320 px. No sideways scrolling, no text on text, no accessibility problem found by axe, no console errors. At 1280 px a few long names in the calendar end in "...".
- 108 views with extreme data: long names, many things due, a day of 11 hours, an empty day, low and narrow windows. "Next" is visible without scrolling in a wide window, and the window buttons never disappear. The known limit: a day of more than about 12 hours, or of about 10 together with a problem line, in a window under about 730 px.
- The Tab key on all six pages, and Windows high contrast.
- A second agent reviewed the branch and said "fix first": 3 critical, 9 important and 13 minor findings. Its second look found the critical ones closed, and named a short list that is now fixed. Its last look said "ship".

**Not checked:** a real Tauri window, a real phone, a screen reader, other browsers.

**Decided for the owner**
- The window draws its own title bar, with five window permissions and nothing else (SHARED, A9). If dragging or snapping feels worse than in a normal window, Windows' own title bar comes back.
- "Due soon" now names the course in words ("Chem, tonight 11:59"), because a colored dot alone is no use to a color-blind reader. The button "10 days" is now "Days". Both differ slightly from the approved pictures.
- In low windows, "Next" stands above the days.
- Chat shows the week as it would be before a change is applied. That was in the approved picture, but not in the plans.

**Open**
- Not designed yet: the list in `DESIGN.md`.
- Impeccable's question about usage data is still not answered. Nothing was sent.

## Plans for one Tauri app, 27 December 2026

**Branch** `docs/tauri-plans`, tag `tauri-plans`. Plans only, no app code. The owner decided that the app is one Tauri desktop app with everything inside it, and rejected the first look.

> **Done on 27 December 2026, with the owner's yes:** `.claude/build-rules.md` and `CLAUDE.md` now describe the Tauri app too. The look "Skyline" is approved too: see the entry above.

**What changed**

| Area | Files |
|---|---|
| Architecture | `docs/plans/SHARED.md`: decisions A1 to A12 with links, rules, folder layout, contracts, both logs. `docs/PRD.md`, mostly part 9. |
| Plans | `docs/plans/01` to `11` rewritten for Rust and Tauri, `00` and `README.md` adjusted |
| Requirements | `docs/prd/11-other-students.md`: S11-10, 11, 12, 22, 23 and 26, since each student now has the app on their own PC. `docs/prd/00-prove-the-risks.md`: the startup test. |

Nothing was created or deleted except this entry. `experiments/`, `DESIGN.md`, `PRODUCT.md`, `docs/design/` and `src/web/core/` are untouched.

**Checked**
- Task numbers stay unique after the build rules' `sed`, each part is under 500 lines, no link or anchor is broken, no reference points to a task that doesn't exist, every M and S requirement has a trace row, every shared name exists in the plan that creates it. By script, all clean.
- First review, of the architecture alone, before the plans were built on it: 2 blockers, 12 serious and 8 small findings. All fixed, except the one about the two rule files above.
- Second review, of the whole set: 3 blockers, 6 serious and 16 small findings. The same reviewer checked the fixes: no blocker left, 3 serious and 6 small points, fixed as proposed and checked by script and by reading, not by a third review.
- Both reviews ran on Opus. The strongest model asked for paid credits, and spending was not allowed.

**Not checked**
- Nothing was compiled. Part 01a, Task 1 is there to prove the shape first, and can still prove a choice wrong.
- How virus scanners react to an unsigned program, how the installer closes an app that only lives in the tray, how well `ocrs` reads, whether Windows signs in by itself after an update, Playwright on the real window while the installed app runs.
- Canvas documentation was not opened (Canvas policy, section 3(j)).

**Decided for the owner**
- All logic in Rust, TypeScript only draws. No helper program, no port for the window.
- Data and backups in `%LOCALAPPDATA%\study-app-data`. Secrets in the Windows Credential Manager.
- The phone uses the same screens through Tailscale. No separate phone app.
- The app starts after signing in to Windows, not before.
- While the look isn't approved, sections are built without their screens (SHARED, rule 12).
- `jiff` 0.2 and not 1, because two other libraries don't know version 1 yet.
- No server in Section 11. It depends on whether a school's Canvas can log in a program without a secret inside it.

**Open for the owner**
- Run `rustup update stable` once. Later, for the phone: Tailscale and ntfy. For the AI: Ollama.

## Design and build rules, 27 December 2026

**Branch** `docs/design-system`, tag `design-system`. It also brings the PRD, the plans, the Section 0 scripts and the removal of the old app into `develop`: they were finished before, but only on this PC.

**What changed**

| Area | Files |
|---|---|
| Rules | `CLAUDE.md`, `.claude/build-rules.md`, this log, `.gitattributes` (same line endings everywhere), two lines in `.gitignore` |
| Product and look | `PRODUCT.md`, `DESIGN.md`, `.impeccable/design.json`, `.impeccable/surfaces/docs-design-today-html.md` |
| Real stylesheet and font | `src/web/core/styles.css`, `src/web/core/fonts/` (Figtree, open license) |
| Pages to look at | `docs/design/today.html`, `docs/design/states.html` |
| Plans | `docs/PRD.md`, `docs/plans/README.md`, `SHARED.md`, and small changes in plans 01, 03, 05, 08 and 09: they now point to the design and the build rules, and no longer wait for answers |

**Checked**
- Both pages in Edge, light and dark, at 1280, 768, 390 and 320 px: no sideways scrolling, controls at least 44 px high on phones, no accessibility problem found by axe, no console errors.
- Done and Undo, a day with nothing due, the Tab key on a computer and on a small phone, and Windows high contrast.
- A second agent reviewed the design. It asked for 8 fixes. All are in, and its final answer was "ship".
- A third agent read the whole branch before it was published. It found no secrets or personal details, and 16 gaps in the rules and plans, such as places where a chat would have stopped to ask. All are fixed.

**Not checked:** other browsers, a real phone, a screen reader, and whether people can say what is next within five seconds.

**Decided for the owner**
- The look is a transit timetable: one flat color for each course, a line for the day, lists instead of cards, no gradients.
- `develop` stands in for `main`.
- The project will bring its own Node 26, from Section 1 on, until the owner installs it. Tried in a separate folder only.
- On the phone, the bar ends up as Today, Calendar, Study, Chat, More.
- A section is merged when everything a chat can check passes. The owner's own checks stay open and are listed.

**Open for the owner**
- Impeccable asks whether it may collect usage data. It was not answered, and nothing was sent. Without an answer it skips its random draw of design ideas, so this look was chosen without that step.
- Does the look please you? Open `docs/design/today.html` in a browser.
