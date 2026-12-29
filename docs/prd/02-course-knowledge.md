# Section 2: Course knowledge

Part of the [main PRD](../PRD.md). Depends on: Section 1.

## Goal

The most complete and honest picture of each course. This is where we beat DormWay.

## Why it matters

Tools lose trust the first time they miss something. No tool can find a deadline the professor never wrote down, so completeness alone is not a promise we can make. What we can promise: everything that is written somewhere is found, and everything that looks missing is pointed out.

## Stories

- As a student, I drop in a syllabus and get every exam, deadline and policy, each with the sentence it came from.
- As a student, I am warned that a course has no exam dates, instead of finding out in week 9.
- As a student, when I fix a date once, it stays fixed.

## Requirements

### Reading the syllabus

| ID | Priority | Requirement |
|---|---|---|
| S2-01 | M | Accept a syllabus from Canvas or by upload: PDF, Word or web page |
| S2-02 | M | Extract exams, graded items, dates, weights, meeting times, rooms, absence policy, late policy and the week-by-week topic schedule |
| S2-03 | M | Reject any extracted item whose quote is not really in the document |
| S2-04 | M | Turn "Week 5" or "the Tuesday after break" into a real date using the term calendar, marked as worked out rather than stated |
| S2-05 | M | One review screen per syllabus: document on one side, items on the other, uncertain ones first, accept all or edit |
| S2-06 | M | If a new version is posted, show only what changed |
| S2-07 | S | Read photos and scanned pages. If they cannot be read, say so. |
| S2-08 | S | Course card: professor and assistant names, contact, office hours, exam rules, allowed materials |

### Deadlines other tools miss

| ID | Priority | Requirement |
|---|---|---|
| S2-10 | M | Read assignment descriptions for extra deadlines, such as "outline due a week before" |
| S2-11 | M | Split discussion posts into two deadlines when replies are due later than the first post |
| S2-12 | M | Record when a quiz opens and closes, its time limit and attempts, not just its due date |
| S2-13 | M | Spot announcements that change a date, a room or an exam's coverage, and suggest the change with the quote |
| S2-14 | M | Notice when a course uses an outside homework site, and warn that its deadlines may not be in Canvas |
| S2-15 | S | Readings from the syllabus become tasks, with page counts where given |
| S2-16 | S | Late-day tracking: "3 allowed, 1 used" |

### Bringing it together

| ID | Priority | Requirement |
|---|---|---|
| S2-20 | M | Import the Canvas calendar link and merge it with everything else |
| S2-21 | M | Recognize the same item from two sources. If unsure, ask instead of merging. |
| S2-22 | M | When sources disagree, show both, ask, and plan with the earlier date until answered |
| S2-23 | M | User corrections beat every source. If the source changes later, tell the user and keep their value. |
| S2-24 | M | Add, edit or hide any item by hand |
| S2-25 | M | Know what is handed in, not handed in, or "can't tell", such as paper hand-ins |

### Coverage report

| ID | Priority | Requirement |
|---|---|---|
| S2-30 | M | Per course: what was found, from where, and what looks missing |
| S2-31 | M | Check the numbers: the syllabus says 10 homeworks, only 7 found. Weights add up to 90%, not 100%. |
| S2-32 | M | Each gap offers a fix: upload a file, add a date, or "this doesn't exist" |
| S2-33 | M | Activity log of every change, with its reason and an undo |

## Example coverage report

> **CHEM 101** - synced 20 minutes ago
> - 14 assignments, all with dates
> - 3 midterms, from the syllabus, page 2
> - Final exam: **no date found**. [Add it] [Remind me in October]
> - The syllabus mentions 10 quizzes, 6 found. The rest may not be posted yet.
> - This course uses an outside homework site. Its deadlines are **not included**. [Add them]
> - Midterm 2: Canvas says Oct 12, the syllabus says Oct 14. **Which is right?**

## Which source wins

1. The user's own correction.
2. The date on the Canvas assignment itself.
3. The syllabus, Canvas page or calendar, treated as equals.
4. An announcement or description read by AI. This is always a suggestion.

If a lower source is **newer** than a higher one and disagrees, it is still shown as a conflict. A professor's recent announcement often beats an old Canvas date.

One case does not ask: both sources agreed, and then the professor changed the Canvas date. The new Canvas date is used, as in part 4 of the main PRD, and the older one is still shown.

## Edge cases

- A syllabus reused from last year, with last year's dates. If most dates fall outside the term, say so and do not import them.
- "Tentative schedule, subject to change". Items are marked tentative.
- One syllabus covering several sections with different meeting times.
- A date with no year, or a weekday that does not match its date.
- Weights that depend on performance, such as "lowest exam counts half".
- A syllabus that is only a link to a website.

## Done when

- [ ] For every real course, a hand-made list of graded items matches the app's found items plus its listed gaps.
- [ ] Every DormWay mistake the user reports passes as a test.
- [ ] No extracted item exists without a real quote or link.
- [ ] A corrected date survives a new sync.
- [ ] With the token removed, the app still works from the calendar link and uploads.
- [ ] A different AI model can be scored on the same syllabi with one command.

## Not here

Matching slides to lectures (Section 6), and calculating grades (Section 9). This section only records the weights.
