# Section 3: Calendar and Today

Part of the [main PRD](../PRD.md). Depends on: Section 2.

## Goal

Open the app and know what matters within five seconds.

## Why it matters

Section 2 may find 80 items. Showing 80 items is not help. This section decides what the student sees first, and gives every question the app has a single, calm place to wait.

## Stories

- As a student, I open the app between classes and see my next thing without scrolling.
- As a student, I see in week 2 that week 9 has three exams.
- As a student, I add "bio quiz Friday" in a few seconds while walking out of class.

## Requirements

### Today

| ID | Priority | Requirement |
|---|---|---|
| S3-01 | M | Top of screen: the single next thing, with its time, place and link |
| S3-02 | M | Below it: today's classes, due today, due tomorrow, and study blocks once Section 4 exists |
| S3-03 | M | Anything due within 24 hours and not handed in stands out, in words as well as color |
| S3-04 | M | Mark things done, which can be undone |
| S3-05 | M | A clear "you're done for today" state |
| S3-06 | M | Connection problems and old data are visible here, not buried in settings |

### Needs you

| ID | Priority | Requirement |
|---|---|---|
| S3-10 | M | One list of everything waiting for an answer: conflicts, suggested changes, gaps, likely matches |
| S3-11 | M | Each question shows its evidence, and can be answered in one tap |
| S3-12 | M | Ordered by what affects the soonest deadline |
| S3-13 | M | "Not now" hides a question until it matters. Questions about past dates remove themselves. |

### Calendar

| ID | Priority | Requirement |
|---|---|---|
| S3-20 | M | Week and month views with classes, deadlines, exams, busy times and study blocks |
| S3-21 | M | Class times created from the syllabus, skipping holidays and breaks |
| S3-22 | M | Busy times such as work, practice or commuting, one-off or repeating |
| S3-23 | M | Open any item to see its source, Canvas link and history, and to edit or hide it |
| S3-24 | M | Cancel or move a single class without affecting the others |
| S3-25 | S | Semester map: one row per week showing how heavy it is, with exam clusters pointed out early |
| S3-26 | S | Import a personal calendar by link, read-only, so the planner avoids those times |
| S3-27 | S | Filter by course or type |
| S3-28 | L | Show study blocks in Google or Apple Calendar. This needs the calendar to be reachable from the internet, which conflicts with keeping the app private, so it needs its own decision. |

### Quick add

| ID | Priority | Requirement |
|---|---|---|
| S3-30 | M | Type "bio quiz friday" and get a filled-in item to confirm |
| S3-31 | M | If the course or date is unclear, show choices instead of guessing |

## What the Today screen looks like

```
Tuesday, Oct 6                               Synced 12 min ago

NEXT    Stats lecture, 11:00, Room 204                in 25 min

DUE     Chem problem set 4      tonight 11:59   NOT HANDED IN
        History reading 3       tomorrow

STUDY   3:00  Bio catch-up: cell membranes      60 min  [Start]
        7:30  Chem problem set 4                45 min  [Start]

NEEDS YOU (1)   Midterm 2: Oct 12 or Oct 14?
```

## Edge cases

- A day with nothing due, or with no classes.
- Something due at 12:00 am. It is shown as "tonight", not as the next morning.
- Clock changes, and travel to another time zone. Deadlines keep the school's time.
- A class that meets on an unusual schedule, such as every second week or for half the semester.
- A "Monday schedule" on a Tuesday after a holiday.
- Finals week, when the normal class pattern stops.

## Done when

- [ ] The user runs a normal week without opening Canvas to check what is due.
- [ ] Someone who has never seen the app can say what is next within five seconds.
- [ ] Every screen works at phone width, and by keyboard alone.
- [ ] Tests cover clock changes, midnight deadlines and holidays.

## Not here

Automatic study blocks (Section 4), notifications (Section 5), and typed conversation (Section 8).
