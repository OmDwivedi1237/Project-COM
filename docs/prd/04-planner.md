# Section 4: Planner

Part of the [main PRD](../PRD.md). Depends on: Section 3.

## Goal

A realistic week the student did not have to build.

## Why it matters

This is the load the user asked to take off their shoulders. Most planning tools fail the same way: they fill every free hour, the student falls behind on day two, and the plan becomes a list of failures. This planner has to be modest, steady and honest about what does not fit.

## Stories

- As a student, my week is planned before I think about it.
- As a student, I am told on Sunday that Thursday is impossible, not on Thursday.
- As a student, when I skip a block, the plan adjusts and nobody makes me feel bad.

## Requirements

### Building the plan

| ID | Priority | Requirement |
|---|---|---|
| S4-01 | M | Place study blocks around classes, busy times and quiet hours, and before deadlines |
| S4-02 | M | Never exceed the daily study limit |
| S4-03 | M | Aim to finish 24 hours before the deadline |
| S4-04 | M | Split long work into several blocks, and spread exam study over several days |
| S4-05 | M | Give each block a specific purpose and links, for example "Problem set 4, first half", not "Chemistry" |
| S4-06 | M | Explain each block in one line: "Exam in 4 days, worth 20%" |
| S4-07 | M | The same inputs always give the same plan |
| S4-08 | S | Break big assignments into steps with their own dates, such as outline, draft and final. The user confirms them. |
| S4-09 | S | Use preferred study times, and avoid two heavy blocks in a row |

### Time estimates

| ID | Priority | Requirement |
|---|---|---|
| S4-10 | M | Every task gets an estimate the user can change |
| S4-11 | M | After a block, ask how it went: done, need more time, or didn't do it |
| S4-12 | S | Learn from real times per course and type: "Your chem problem sets take about 2.5 hours" |

### When things change

| ID | Priority | Requirement |
|---|---|---|
| S4-20 | M | Replan when a deadline, class, busy time or estimate changes |
| S4-21 | M | Move as little as possible. Blocks starting within 3 hours stay unless they have become pointless. |
| S4-22 | M | Pinned blocks never move. If one now causes a problem, ask. |
| S4-23 | M | Move an unfinished block once. After that, ask whether to shorten, keep or drop it. |
| S4-24 | M | Show what changed and why, with undo |
| S4-25 | M | "I'm sick" or "I'm away" clears chosen days and replans around them |
| S4-26 | S | "Light day" and "I have extra time today" buttons |

### When it does not fit

| ID | Priority | Requirement |
|---|---|---|
| S4-30 | M | Say so as soon as it is known, and name exactly what does not fit |
| S4-31 | M | Offer real choices: raise the limit on a certain day, start earlier, shorten something, or skip something, with the cost of each |
| S4-32 | M | Never silently drop work, and never silently break the limit |

## Starting time estimates

These are guesses to begin with. Real times replace them.

| Work | Starting estimate |
|---|---|
| Reading | 3 minutes a page, or 45 minutes if the length is unknown |
| Problem set | 2 hours |
| Essay | 1 hour for each 250 words |
| Discussion post with replies | 45 minutes |
| Quiz | 1 hour of study |
| Midterm | 6 hours over the 5 days before |
| Final exam | 10 hours over the 10 days before |
| Missed lecture | 60 minutes |

## How it chooses what comes first

In this order:
1. Will it be late if it does not start now?
2. How soon is it due?
3. How much of the grade is it worth?
4. Has it been started?

The 24-hour target is for work that is handed in. Study for a quiz or an exam runs over the days before it and ends the evening before, as in the exam plan of Section 10.

Section 9 later adds a fifth: is the course's grade at risk? A 0.5% task never pushes out exam study.

## Example: when it does not fit

> **Wednesday is over by 2 hours.** You have a history essay, chem problem set 5 and stats quiz study.
> - Start the essay Monday (moves your free evening)
> - Raise Wednesday's limit to 5 hours
> - Shorten stats study to 30 minutes (quiz is worth 1%)
> - I'll handle it myself

## Edge cases

- Everything is due on the same day.
- Something is added that is due in three hours.
- An item with no weight, no estimate or no due date.
- A task finished early. Its remaining blocks disappear, and the freed time stays free.
- The app was closed for a week. It makes a fresh plan and asks about old items once, as a group.
- No free time at all for several days.

## Done when

- [ ] No block overlaps a class, busy time or quiet hours, breaks the daily limit, or lands after its deadline. This is checked on thousands of generated weeks.
- [ ] The same inputs give the same plan.
- [ ] Changing one deadline leaves unrelated days alone.
- [ ] The user follows the plan for one real week, and spends under 10 minutes adjusting it.

## Not here

Reminders about blocks (Section 5), and the study tools used inside a block (Section 10).
