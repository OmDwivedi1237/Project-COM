# Product

<!-- impeccable:product-schema 1 -->

Product facts for design work, confirmed 2026-12-27. Requirements live in [docs/PRD.md](docs/PRD.md), which wins if the two disagree. The shell and Settings exist, and each section adds its screens.

## Platform

web (React inside a Tauri 2 window on Windows, and the same screens in the phone's browser)

## Users

- **Now:** one college student, the owner, on their own Canvas account and their own Windows PC. Their job is to know what matters next and start studying, without spending study time on planning.
- **Designed for as well:** classmates who have never seen the app. Screens must make sense without its author explaining them, and setup must guide a first-time user. Accounts for other students are only built if Section 11 is approved, which includes the school's approval.
- **Not for:** professors, parents, or anyone who wants coursework done for them.

## Product Purpose

A personal academic assistant that reads what professors post in Canvas and runs the semester's logistics: what is due, what was covered, what was missed and what it is worth. It turns that into a realistic plan, changes the plan when life happens, and brings up the right material at the right time.

> When I miss a lecture or a deadline changes, my week replans itself, and my phone tells me what to study next, with the link.

It succeeds if, for four straight weeks of a real semester, planning takes under 10 minutes a week, no deadline is missed because of the app, no wrong date is shown as certain, and it is opened at least 5 days a week. The full list is in PRD part 12.

## Positioning

A missed lecture becomes a scheduled catch-up block with that day's topic, slides and recording, and the rest of the week rearranges around it. Every date shows where it came from, and what could not be found is listed instead of hidden.

## Operating Context

- **PC first:** mostly open at a desk while studying. The phone is for notifications and quick answers, but every screen still works at phone width, with Today, Calendar, Study and Chat one tap away.
- **Weekly rhythm:** a weekly plan on Sunday evening, a brief each morning, study blocks opened from a notification, and changes accepted with one tap.
- **Sources:** Canvas, syllabus files, announcements, slides, recordings, a calendar link and the student's own uploads. Professors use all of these inconsistently.
- **Where it runs:** the app, database and AI run on the student's PC, and the phone opens the same screens over a private connection. The PC can be off or asleep, so screens must be able to show how old their data is.

## Capabilities and Constraints

Most of this is planned, not built: [docs/PRD.md](docs/PRD.md) says what exists. Section 0 is still testing whether slide matching, local AI, phone messages and Canvas access work well enough.

- **Screens:** Today, Needs you, Calendar, Course, Library, Study, Chat, Activity, Settings.
- **Stack, already decided:** one Tauri 2 app for Windows. Rust decides, stores and connects, and TypeScript with React only draws. Details are in [docs/plans/SHARED.md](docs/plans/SHARED.md).
- **Canvas is read-only.** The app never submits, posts or messages anyone.
- **Three levels of autonomy:** it Acts (recorded, can be undone), Asks (waits for one tap in Needs you), or Never does it.
- **Private by default.** Course data stays on the PC, and notifications never include grades or absence counts.
- **AI output is always labeled** as AI-generated.
- **Terms:** study block, catch-up, class meeting, material, pinned, Needs you, coverage. Slide matches are "confirmed" or "likely", and a likely one is always shown as "maybe".
- **Undecided:** iPhone or Android, first courses, realistic study hours and quiet hours.

## Brand Commitments

- **Name:** "Project COM", for now. It is provisional, so keep it easy to replace. "Canvas Study Assistant" was the earlier working title.
- **Voice, from the PRD's rules and examples:** short, plain and specific, with real times and numbers. It says when it doesn't know. It never guilt-trips: missed work is replanned or dropped on purpose.
- No logo or other brand assets exist.

## Evidence on Hand

- Example wording and a full example week are in PRD part 2. They are made up.
- The owner tried DormWay and found it got many things wrong and missed others. The specific examples are not collected yet.
- Test results belong in [docs/results/00-results.md](docs/results/00-results.md). All are still waiting.
- There are no testimonials, user numbers, screenshots or measured results. Do not invent any.
- The repo is public, so real course names, grades, files and quotes never go in it. Use made-up courses in designs.

## Product Principles

1. **Take the load off.** Act by default, and hold back only where a mistake would cost something.
2. **Show the source, the conflict and the gap.** Never present a guess as certain.
3. **The student has the last word.** Corrections win over every sync, and everything can be undone.
4. **No guilt.** No growing pile of red, and few interruptions.
5. **Fail loudly.** Say what broke and how old the data is.

## Accessibility & Inclusion

- Every screen works with a keyboard alone and with a screen reader.
- Contrast is readable, and color is never the only signal.
- No sideways scrolling at 320 px, and targets are at least 24 by 24 px (WCAG 2.2, 1.4.10 and 2.5.8).
- Automatic accessibility checks are planned for every screen, in light and dark, at the widths listed in DESIGN.md.
