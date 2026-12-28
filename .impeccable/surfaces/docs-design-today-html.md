---
version: 1
slug: "docs-design-today-html"
primary_target: "docs/design/today.html"
related_targets: ["src/web/core/styles.css", "src/web/core/screens.css", "docs/design/calendar.html", "docs/design/course.html", "docs/design/study.html", "docs/design/chat.html", "docs/design/states.html"]
---

# Skyline

**Scope:** Today, Calendar, Course, Study, Chat, and the shared parts every later screen extends.
**Mode:** operate.
**Audience and job:** a student at a desk, or walking between classes, who needs to know what is next and which day is full within five seconds.
**Constraints:** plain CSS, light and dark, usable at 320 px, fonts served by the app itself. No grades outside the course page (plan 09). All course data shown is made up.
**What would feel wrong:** gradients, glow, glass, stat tiles, a wall of cards, a growing pile of red, an outdated or phone-like look.
**Decided by:** the owner. They rejected the first look, asked for "something unique functional, eyecandy but not obnoxious, modern but not full on ios weird modern", picked "Skyline" from several pictures, and approved these screens on 27 December 2026.

## Direction contract

- **THESIS:** Your time is a row of buildings. Height is hours, color is the course.
- **OWN-WORLD:** Warm gray and near-black, Geist, thin rules, flat blocks in eight clear course colors. Nothing else has color.
- **STORY:** The student sees which day is full, what moved and why, then what is next, what is due and what the app needs to know.
- **FIRST VIEWPORT:** Title bar with the command box, navigation at the left, ten days as stacks of blocks, and below them Next, Due soon and Needs you.
- **FORM:** The block returns everywhere: at its hour in the calendar, as weight and score on the course page, draining as the study timer, as a preview in chat.
- **FINISH:** "unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance"
