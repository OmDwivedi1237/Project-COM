# Build log

What was built, how it was checked, and how to undo it. Newest first. The rules are in [.claude/build-rules.md](../.claude/build-rules.md).

To undo a whole entry, on a new branch from `develop`: `git revert -m 1 <merge commit>`.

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
