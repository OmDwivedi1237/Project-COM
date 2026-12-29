# Section 1: Foundation and Canvas connection

Part of the [main PRD](../PRD.md). Depends on: Section 0.

## Goal

A reliable, replaceable link to Canvas that the rest of the app can trust.

## Why it matters

Everything else is only as good as this data. A planner built on a sync that quietly failed on Tuesday is worse than no planner, because the student believes it. This section is also where the login roads are kept open.

## Stories

- As a student, I connect Canvas in a few minutes by following pictures, not documentation.
- As a student, I am told days before my connection expires, and replacing it takes under a minute.
- As a student, if Canvas is down, I still see my last good data and how old it is.

## Requirements

### Setup

| ID | Priority | Requirement |
|---|---|---|
| S1-01 | M | Guided setup: enter the school's Canvas address, follow step-by-step instructions to make a token, paste it, see your name and courses as confirmation |
| S1-02 | M | Ask for the token's expiry date, defaulting to 30 days from today |
| S1-03 | M | Explain clear causes when setup fails: wrong address, wrong token, blocked by the school, no internet |
| S1-04 | M | Choose which courses to follow, with old, non-credit and organization courses unticked |
| S1-05 | S | Give each course a short name and color |

### Sync

| ID | Priority | Requirement |
|---|---|---|
| S1-10 | M | Read courses, assignments, submission status, modules, pages, files, announcements, syllabus and calendar events |
| S1-11 | M | Run on a schedule, when the PC wakes, and on demand |
| S1-12 | M | Detect additions, changes and removals, and keep the history of each change |
| S1-13 | M | An item that vanishes from Canvas is marked "removed in Canvas", not deleted |
| S1-14 | M | A partly failed sync keeps the good parts, and names what failed |
| S1-15 | M | Respect Canvas's limits: slow down when told to, and never flood it |
| S1-16 | M | Download files only when needed, and again only when they change |
| S1-17 | S | Sync courses with near deadlines more often than quiet ones |

### Connection health

| ID | Priority | Requirement |
|---|---|---|
| S1-20 | M | Always show one state: working, expiring, expired, blocked or offline, plus the last successful sync |
| S1-21 | M | Remind at 7, 3 and 1 days before expiry, with a direct link to replace the token |
| S1-22 | M | Replacing a token loses nothing, and refuses a token that belongs to a different Canvas user |
| S1-23 | M | Tell "expired" apart from "this course blocks that page", so one hidden page does not look like a broken login |

### Foundation

| ID | Priority | Requirement |
|---|---|---|
| S1-30 | M | The app starts by itself when the user signs in to Windows, keeps working with its window closed, and recovers from a restart without help |
| S1-31 | M | The token is stored encrypted, and never reaches the screens, logs, AI, notifications or backups |
| S1-32 | M | Automatic daily backup, one-click restore, and full export |
| S1-33 | M | The app is reachable only by the user, even on shared campus wifi |
| S1-34 | M | Every record has an owner |
| S1-35 | S | Backups can be saved to a folder the user picks, such as a cloud drive. The token is not included. |
| S1-36 | M | Delete everything the app stored, after a typed confirmation |

## How the roads stay open here

The rest of the app never sees a token. It asks the connection for "this course's assignments" and gets them, or gets one of the states in S1-20. Two connections exist from the start: the real token, and a simulated official login used in tests. The simulated one expires hourly, renews itself, and can be told to refuse. If both pass the same tests, swapping in the real thing later is a contained job.

## Edge cases

- The student has hundreds of old courses.
- A course is unpublished until the first day, then appears with everything at once.
- A course is dropped or added mid-semester.
- A professor bulk-shifts every due date by a week. This is one summary message, not 30.
- Two assignments have the same name.
- Due at 11:59 pm versus midnight, and a school in a different time zone from the PC.
- A very large file, or a video, that should be linked and not downloaded.
- The PC was off for five days.

## Done when

- [ ] All followed courses sync, and a due date changed in Canvas appears after the next sync.
- [ ] The same tests pass with a token and with the simulated official login.
- [ ] A backup restores into a clean copy, and that copy runs.
- [ ] Two test users cannot see each other's data.
- [ ] An expired token gives a clear message, and old data stays usable.
- [ ] A search of the logs and database finds no readable token.

## Not here

Reading what is inside files (Section 2), and official login for real (Section 11).
