# Build log

What was built, how it was checked, and how to undo it. Newest first. The rules are in [.claude/build-rules.md](../.claude/build-rules.md).

To undo a whole entry, on a new branch from `develop`: `git revert -m 1 <merge commit>`.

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
