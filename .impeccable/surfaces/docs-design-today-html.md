---
version: 1
slug: "docs-design-today-html"
primary_target: "docs/design/today.html"
related_targets: ["src/web/core/styles.css"]
---

# Today

**Scope:** the Today screen and the shared stylesheet every later screen extends.
**Mode:** operate.
**Audience and job:** a student at a desk, or walking between classes, who needs to know what is next within five seconds.
**Constraints:** plain CSS, light and dark, usable at 320 px, fonts served by the app itself (the content security policy allows nothing else). Desktop navigation is a row on top, phone navigation a bar at the bottom (plan 03b). All course data shown is made up.
**What would feel wrong:** gradients, glow, glass, stat tiles, a wall of cards, a growing pile of red.
**Decided by:** the owner asked for "nice, clean, still modern and pretty looking, but not some AI slop" and delegated the choice. No decision page was shown.

## Direction contract

- **THESIS:** The day is a line you travel, not a dashboard you monitor. It refuses the grid of cards and stat tiles that student planners ship.
- **OWN-WORLD:** Transit timetable. Cool white ground, dark spruce shell, one flat color per course used as a line and as the fill of the Next panel, one clear sans with aligned figures. No gradients. Shadows only on things that float.
- **STORY:** The student sees what is next, where and when, then what must be handed in, then the rest of the day in order, and trusts that a moved block says where it came from.
- **FIRST VIEWPORT:** Spruce bar with navigation across the top. Date and data freshness on one line, quick add at its right. Left, 60 percent: the Next panel filled with the course color, its time at the largest size on the page, one white button to open it. Under it the day line: times in a column, a colored line with stops, a marker for now. Right, 40 percent: Due, then Needs you.
- **FORM:** Timetable day line, first of seven candidates by resonance. seed: none (roll skipped; it waits for the owner's own answer about sharing usage data).
- **FINISH:** "unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance"
