# Implementation plan: Section 7, Attendance and catch-up

The one plan for this section. It has 2 parts, built in this order. Finish one part, run its checks and commit before starting the next.

| Part | What works after it |
|---|---|
| [07a Attendance](#part-07a-attendance) | One tap for a missed class, and your own count against the course's rule |
| [07b Catch-up](#part-07b-catch-up) | A missed class becomes one study block with everything in it |

Inside a part, "this plan" means that part, and "Task 3" means that part's Task 3. A task in another part is written with its label, such as "07a, Task 3".

## Needs the user

### For part 07a
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | Is the rule the app read for each course right? | It counts at once, says "as the app read it" with the quote beside it, and waits for [Right] or [Change] |
| 2 | Excused classes, if the syllabus doesn't say | They don't count, and the page says this is assumed |
| 3 | Lectures and labs, if the syllabus names one number | They count together, which is the stricter reading. [Count them apart] |
| 4 | Going through the classes of your real courses once, to compare with your own count | Section 7 stays open until it is done |

### For part 07b
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | A catch-up takes 60 minutes | Yes (PRD, Section 4). Setting `catchUpMinutes`, and it can be changed on each block. |
| 2 | A catch-up may move other blocks to get a place before the next class | Yes, if no other work loses time or misses its deadline |
| 3 | The app creates catch-ups by itself | Yes, as PRD part 4 says. `addCatchUps: "asks"` makes it ask each time. |
| 4 | **Mark one real missed lecture**, follow its block, and note what was missing (Task 9) | Section 7 stays open until it is done |

## Part 07a: Attendance
### Summary
The app assumes the student was there. One tap says otherwise: missed, excused, late or cancelled, for one class or several, always with undo. One pure function counts absences under each course's own rule and always calls the result "your own count". Once a week the app asks whether anything was missed, and "What if I miss this one?" answers with facts only. Catch-up blocks follow in [07b](#part-07b-catch-up).

### User Story
As a student, I know how many absences I have left, by my own count, before I use one, so that a missed class never becomes a surprise in my grade.

### Problem -> Solution
The rule stands on page 4 of the syllabus and the count is in my head -> one tap for each missed class, and the count, the rule and its quote in one place.

### Metadata
- **Complexity**: Medium (about 20 small files)
- **Source PRD**: [docs/prd/07-attendance-and-catchup.md](../prd/07-attendance-and-catchup.md): S7-01 to S7-07, S7-20, S7-21
- **Needs first**: [02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), [03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), [03b](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add), [04b](04-planner.plan.md#part-04b-living-with-the-plan), [05a](05-phone-and-briefs.plan.md#part-05a-messages), [06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides)
- **Part 9 proofs**: none are assigned to Section 7

### What Section 0 decides
| Result | What changes here |
|---|---|
| 0C: the AI reads policies badly | Nothing breaks. The student types the rule. The form is the same. |
| 0D: messages don't work | The weekly question is only in Needs you |

### UX Design
```
TODAY                                       COURSE PAGE, ABSENCES                       (your own count)
 CLASSES TODAY                               2 of 3 used, 1 left
  10:00  Bio, Hall 3       [Missed it]        Mon Sep 14 missed   Wed Sep 30 missed   Mon Sep 21 excused
  11:00  Stats, Room 204                      "More than 3 unexcused absences will lower your final
                                               grade by one letter."  Syllabus, page 4
 after the tap:                               As the app read it: 3 may be missed, excused ones don't
  Bio: missed. 2 of 3 used (your own count)   count.   [Right]  [Change]
  [Undo]  [It was excused]  [Cancelled]       [Mark several]
```
```
DID YOU MISS ANY CLASS?   Mon Sep 28 - Sun Oct 4        WHAT IF I MISS THIS ONE?   Stats, Thu Oct 8, 11:00
 [ ] Mon 10:00 Bio     [ ] Tue 11:00 Stats               The attendance rule of this course is not known.
 [x] Wed 10:00 Bio     [ ] Thu 11:00 Stats               Quiz 3 is in this class (2%).
 The ticked ones were  (o) missed ( ) excused            Topic: Confidence intervals.
 [ ] I was sick: clear my study blocks too               Catching up is planned with 60 min.
 [Save]   [I was at all of them]                         Midterm 2 is on Mon Oct 12, 4 days later.
```
| Touchpoint | Behavior |
|---|---|
| Class on Today, in the calendar panel, on the lecture page | [Missed it] from the start of the class. Panel and lecture page have all four: [Missed] [Excused] [Late] [Cancelled]. |
| Class that has not started | [What if I miss this one?], and in the panel "I will miss this" |
| 04b's [Sick or away] | After saving: "3 classes on these days. [Mark them missed]". Never by itself. |
| Needs you | `missed_week`, `absence_rule`, `absence_limit` |

### Mandatory Reading
[Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar): CLASS_MEETING, CHANGE_SIGNAL, Task 4. [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link): QUESTION_CONTRACT, TASK_VIEW, Tasks 1, 5. [Part 01a](01-canvas-connection.plan.md#part-01a-foundation): ACTIVITY_PATTERN, JOB_PATTERN, TEST_STRUCTURE. [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages): MESSAGE_KIND. `docs/prd/07-attendance-and-catchup.md`.

### External Documentation
No external research needed. How professors word these rules is known only from the real syllabi of 0C.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: MIGRATION_PATTERN, REPOSITORY_PATTERN, SERVICE_AND_ROUTE_PATTERN, ACTIVITY_PATTERN, JOB_PATTERN, TEST_STRUCTURE (01a), QUESTION_CONTRACT (02b), CHANGE_SIGNAL (03a), MESSAGE_KIND (05a). This plan adds two, also **planned, not yet real code**.

#### ATTENDANCE
```sql
CREATE TABLE attendance (           -- only what the student said. No row: assumed attended.
  owner_id TEXT NOT NULL REFERENCES owner(id), meeting_id TEXT NOT NULL,
  mark TEXT NOT NULL,               -- missed | excused | late
  class_on TEXT NOT NULL,           -- the day the class was on when it was marked, in the school's zone
  marked_at TEXT NOT NULL,
  PRIMARY KEY (owner_id, meeting_id),
  FOREIGN KEY (owner_id, meeting_id) REFERENCES class_meeting(owner_id, id)
) STRICT;
```
```ts
// src/server/attendance/marks.ts - how every other section reads and changes attendance
export type Mark = "missed" | "excused" | "late";
export function markClasses(db: OwnerDb, input: { meetingIds: string[]; mark: Mark | "attended" }, now: Date): { activityId: string | null };
export function listMarks(db: OwnerDb, filter: { courseId?: string; from?: string; to?: string }): MarkedClass[];   // only those that count now
export interface MarkedClass { meeting: ClassMeeting; mark: Mark; markedAt: string }
```
`listMarks` joins the table with `listMeetings` and leaves out a mark whose class is cancelled, no longer there, or now on another day than `class_on`. The row stays, so putting the class back brings the mark back. `Change` (03a) gets the area `attendance`, announced by `markClasses` and its undo.

#### ABSENCE_RULE
```ts
// src/shared/attendance/absence-rule.ts - stored in the course's `policy` entry of type "absence" (02b), as details.absenceRule
export interface AbsenceRule {
  mode: "limit" | "points" | "no_limit" | "unknown";      // no_limit: the student said there is none
  groups: { kinds: ClassMeeting["kind"][]; allowed: number }[];   // allowed: how many may be missed WITHOUT a penalty
  latesPerAbsence: number | null;                         // null: lates don't count
  doExcusedCount: boolean;
}
export function readAbsenceRule(text: string): { rule: AbsenceRule; assumed: ("excused" | "kinds")[] };   // Task 2
// src/shared/attendance/count-absences.ts - pure. The only place where absences are counted.
export function countAbsences(rule: AbsenceRule, marks: { kind: ClassMeeting["kind"]; mark: Mark }[]): GroupCount[];
export interface GroupCount { kinds: ClassMeeting["kind"][]; missed: number; excused: number; lates: number;
  used: number; latesOver: number; allowed: number | null; left: number | null;
  state: "no_limit_known" | "ok" | "one_left" | "reached" | "over" }
export function countWords(count: GroupCount, held: number, mode: AbsenceRule["mode"]): string;   // always ends with "(your own count)"
// src/server/attendance/absences.ts
export function absencesOf(db: OwnerDb, courseId: string, now: Date): { words: string[]; counts: GroupCount[]; rule: AbsenceRule;
  readBy: "you" | "app" | null; sources: SourceLine[] };
```

### Files to Change
| File | Action | Justification |
|---|---|---|
| `src/server/core/migrations/0012-attendance.sql` | CREATE | `attendance` |
| `src/shared/attendance/`: `absence-rule.ts`, `read-absence-rule.ts`, `count-absences.ts`, `what-if.ts` | CREATE | Pure rules |
| `src/server/attendance/`: `marks.ts`, `absences.ts`, `attendance-questions.ts`, `weekly-question.ts`, `what-if.ts`, `routes.ts` | CREATE | Behavior |
| `src/server/core/changes.ts`, `src/server/app.ts`, `src/shared/knowledge/field-schemas.ts` | UPDATE | Area `attendance`; wiring; `absenceRule` in the `policy` schema |
| `src/server/knowledge/questions.ts`, `src/web/course/QuestionCard.tsx` | UPDATE | An option may open a page of the app (`path`, 02b) |
| `src/web/attendance/`: `MissedButton.tsx`, `ClassMarks.tsx`, `MarkSeveral.tsx`, `Absences.tsx`, `AbsenceRuleForm.tsx`, `WhatIf.tsx` | CREATE | Screens |
| `src/web/calendar/TodayPage.tsx`, `MeetingPanel.tsx`, `src/web/materials/LecturePage.tsx`, `src/web/course/CoursePage.tsx`, `src/web/planner/DayButtons.tsx` | UPDATE | Where they appear |
| `tests/shared/attendance/`, `tests/server/attendance/` | CREATE | Tests |

### NOT Building
- Section 7 has no L items.
- Catch-up blocks, their messages, the email and missed exams: [07b](#part-07b-catch-up).
- Reading attendance from Canvas or any roll-call tool. The count is the user's own.
- Guessing that a class was missed, from the phone's place or from silence.
- The effect of attendance points on the grade (Section 9).

### Step-by-Step Tasks

#### 07a, Task 1: Marking classes (S7-01, S7-02)
- **ACTION**: Write migration `0012`, `marks.ts`, the routes, `MissedButton.tsx`, `ClassMarks.tsx` and `MarkSeveral.tsx`.
- **MIRROR**: ATTENDANCE, ACTIVITY_PATTERN, SERVICE_AND_ROUTE_PATTERN
- **IMPLEMENT**: `POST /api/attendance` takes `{ meetingIds, mark }`, 1 to 100 ids. One transaction: all or nothing, one activity entry ("Marked 3 classes missed, Mon Oct 5 to Wed Oct 7"), one undo. The same mark again changes nothing and writes no entry. `attended` deletes the row.
- **IMPLEMENT**, "cancelled" is not a mark. It calls `changeMeeting` (03a) with `because` "You said it was cancelled". So the calendar, the topics (06b) and the free time follow, and there is one truth about cancelled classes.
- **IMPLEMENT**, what may be marked: any class of the term that has started, and coming ones up to 14 days ahead ("sick Monday to Wednesday", said on Monday). "Late" only after the start. A cancelled class is refused with `class_cancelled`.
- **IMPLEMENT**, several at once: from, to, courses. The list shows the classes really held, ticked by the student, and one mark for all. "I was sick: clear my study blocks too" also calls `clearDays` (04b) for those of the days that are today or later. These are two entries in Activity, and [Undo] on the page undoes both.
- **IMPLEMENT**, undo puts back the marks from before, for all classes of the entry. If one of them was marked differently since, it is `conflict` and names the class. [I was there] works at any time, whatever happened in between.

| Later event | Mark | Count |
|---|---|---|
| The class turns out to be cancelled | Row stays, has no effect | Goes down by itself |
| It is put back | Has effect again | Goes up again |
| It is moved to another hour of that day | Stays | Same |
| It is moved to another day | No effect. That class was not missed: it is still to come, or is asked about anew. | Goes down |
| The pattern changes, and 03a hands the row on | Stays, the id is the same | Same |
| The course is no longer followed | No effect until it is followed again | - |

- **GOTCHA**: two tabs, or a tap twice: the second request finds the mark in place and answers "saved".
- **VALIDATE**: each row of the table; undo, undo after a change (`conflict`), undo of three; a sick range with a class outside the ticks; another owner's meeting (`not_found`, and nothing of the batch is saved); a restore keeps the marks; a sync, a new syllabus and a time change leave the table untouched.

#### 07a, Task 2: What the rule says (S7-04, S7-07)
- **ACTION**: Build `read-absence-rule.ts` (pure), `AbsenceRuleForm.tsx`, and the question `absence_rule`.
- **MIRROR**: ABSENCE_RULE, FACT_MODEL (02b)
- **IMPLEMENT**: the AI has already copied the policy (02a). Code reads the number out of the **quote**, never out of the AI's own `limit`: that field can't tell "more than 3" from "3 or more". First the sentence about lates is taken out, then these patterns, numbers as digits or words:

| Wording | `allowed` |
|---|---|
| "up to 3", "no more than 3", "may miss 3", "3 absences are allowed", "maximum of 3" | 3 |
| "more than 3", "after 3 absences", "beyond 3", "after the third" | 3 |
| "3 or more", "3 absences will result in", "the third absence results in" | **2** |
| "two lates count as one absence" | `latesPerAbsence` 2 |
| "unexcused", "excused absences do not count" / "for any reason", "excused or not" | `doExcusedCount` false / true. Neither: false, and "assumed" |
| "lab" or "lecture" next to the number | A group of its own |
| No number, but points or a percentage of the grade | `points` |

- **IMPLEMENT**, when in doubt it is `unknown`: two different numbers for the same kind; a number that no pattern used, unless it belongs to a percentage, points or a letter grade; "80% of all classes"; "two weeks of class"; "attendance is expected".
- **Tried** with a throwaway version on 21 sentences we made up: 11 give the right limit, 1 is points, 9 are unknown, none gives a wrong number. "3 lecture absences and 1 lab absence" first lost the lab, which is why left-over numbers now mean unknown. Real syllabi will bring new wordings, and those end as unknown.
- **IMPLEMENT**, the form: "How many can you miss without a penalty?" with the quote above it; lecture and lab together or apart; lates; excused; "It is graded with points"; "There is no limit". For a percentage it helps: "This course has 28 classes. 80% means 5 can be missed." The number is filled in only on a tap, since the classes may still change.
- **IMPLEMENT**, [Right] and [Change] store the entry as the student's value with `setUserValue`, or `addCourseEntry` if the course has no policy entry. So undo works, no sync overwrites it, and a new syllabus that says something else asks (02b, `source_changed`).
- **IMPLEMENT**, `absence_rule:<courseId>`, asked once, at the first mark in a course whose rule is `unknown`: "How many Bio classes can you miss?" with the quote if there is one. [Enter the rule] (`path`) [The syllabus doesn't say]. The second stores `unknown` as the student's value, so it is not asked again.
- **GOTCHA**: a policy in conflict (syllabus against Canvas page) already asks through 02b. Until then `Chosen.value` is used, as everywhere.
- **VALIDATE**: the 21 sentences as a table test; an unconfirmed rule shows "as the app read it"; a confirmed one survives a sync and a new syllabus; no policy entry.

#### 07a, Task 3: Counting (S7-04, S7-06, S7-07)
- **ACTION**: Build `count-absences.ts` (pure), `absences.ts` and `Absences.tsx`.
- **MIRROR**: ABSENCE_RULE
- **IMPLEMENT**, for each group of the rule, over the marks from `listMarks`:
```
used  = missed + (doExcusedCount ? excused : 0) + (latesPerAbsence ? floor(lates / latesPerAbsence) : 0)
left  = the larger of 0 and allowed - used
state = no limit: no_limit_known | used is 0: ok | used > allowed: over | used = allowed: reached | left is 1: one_left | ok
kinds that no group names, but that have marks: a group of their own without a limit
```
- **Worked cases**, all run through the throwaway version:

| Rule | Marks | Result |
|---|---|---|
| 3 for all | 2 missed | 2 of 3, one left |
| 3 for all | 3 missed / 4 missed | 3 of 3, reached / 4 of 3, over |
| 3, two lates are one absence | 1 missed, 3 late | 1 + 1 = 2 of 3, one left, and 1 late over |
| 3, lates not mentioned | 3 late | 0 of 3. "3 lates. The syllabus doesn't say that they count." |
| Lectures 3, labs 1 | 2 lectures, 1 lab | Lectures 2 of 3, one left. Labs 1 of 1, reached. |
| Lectures 3 only | 1 lecture, 1 lab | Lectures 1 of 3. Labs: 1 missed, no limit known. |
| 3 for all, excused don't count / count | 1 missed, 2 excused | 1 of 3, ok / 3 of 3, reached |
| 3 for all | 2 missed, one of them later cancelled | 1 of 3 |
| 0 | nothing / 1 missed | ok, "no absences are allowed" / over |
| 1 | nothing | ok. No warning: nothing was used. |
| Points | 2 missed of 9 held | "You missed 2 of 9 classes so far. Attendance is graded." No limit is made up. |
| Unknown | 2 missed | "You missed 2 classes. The rule of this course is not known." |

- **IMPLEMENT**, words: `countWords` makes them for every screen, and every text ends with "(your own count)". The page adds once: "Your professor's record decides." Coming classes that are marked count too, and are named: "including Wed Oct 7".
- **GOTCHA**: a class with an exam in it is still a class (03a keeps it in `listMeetings`). Missing it counts as an absence.
- **GOTCHA**: absences are counted when shown, never stored. So undo, a cancelled class or a corrected rule can't leave a wrong number behind.
- **VALIDATE**: each case; a test that reads every text of the area and fails on a count without "your own count"; by the user: the count of each real course against a count by hand (07b, Task 9).

#### 07a, Task 4: Warnings (S7-05)
- **ACTION**: Build `attendance-questions.ts`.
- **MIRROR**: QUESTION_CONTRACT, CHANGE_SIGNAL
- **IMPLEMENT**: at once on the page after the tap, and as a question `absence_limit:<courseId>:<kinds>`, with the penalty as evidence, word for word with its page:

| State | Text |
|---|---|
| `one_left` | "Bio: 2 of 3 absences used, one left (your own count)." |
| `reached` | "Bio: all 3 absences are used (your own count). The next one has this effect:" |
| `over` | "Bio: 4 absences, 3 are allowed (your own count)." |

- Options: [OK] and [That's not the rule] (`path` to the form). `evidenceHash` is state and `used`, so each step is told once. It is asked and withdrawn by a handler for `attendance`, `meetings` and `course`, and expires at the end of the term.
- **IMPLEMENT**: never on the phone's lock screen, because no message may contain an absence count (05a). `/api/today` contains no count either, because the phone keeps that answer (05b). The line after a tap comes from its own request, and the question is `isPrivate` (02b), so it is counted on Today but never its `firstQuestion`.
- **GOTCHA**: no quote for the penalty: "The syllabus says nothing about what happens then", never an invented penalty.
- **VALIDATE**: 1, 2, 3, 4 absences one after the other; undo withdraws the question; a class that is cancelled later; both groups of a lab rule; `/api/today` searched for a marked count, with `absence_limit` as the only open question.

#### 07a, Task 5: The weekly question (S7-03)
- **ACTION**: Build `weekly-question.ts` and a small message kind.
- **MIRROR**: JOB_PATTERN, MESSAGE_KIND
- **IMPLEMENT**: at `weeklyPlanAt` (Sunday 6 pm) one question with the fixed key `missed_week`: "Did you miss any class this week?" [I was at all of them] [I missed something] (`path`: the list of Task 1, filled with these days). The days go from the last answer to now, at most 14. No class was held: no question. Classes that are already marked are shown as marked. It expires after 7 days. No answer means attended, as always.
- **IMPLEMENT**, the message: `registerMessageKind` with kind `missed_week`, whose candidate has `form: "line"`, `goesTo: "weekly"`, `item` `missed_week@<day>`, `sendAt` one hour before `weeklyPlanAt`, `validUntil` 10 pm, and the line "Did you miss any class? Tap to say." So it adds no message, and the limits of 05a hold. If the weekly plan is switched off, the question is still in Needs you. The page that the weekly message opens shows the open `missed_week` card on top, so "Tap to say" is true.
- **IMPLEMENT**: only while the question is open or about to open. If all classes of the week were marked by hand already, it still asks, since another one may be missing.
- **IMPLEMENT**, courses without class times: the same page lists their new recordings (07b, Task 7).
- **GOTCHA**: the weekly message has room for 39 words. The line has 8, and the first text of 05a about 10.
- **GOTCHA**: the line names no course and no number.
- **VALIDATE**: a week with classes, in a break (nothing), three weeks away (one question, 14 days); answered on Sunday, asked again next Sunday; PC off on Sunday (the line waits at ntfy with the weekly message, the question appears after waking); the test "nothing private" of 05a.

#### 07a, Task 6: "What if I miss this one?" (S7-20, S7-21, both S)
- **ACTION**: Build `src/shared/attendance/what-if.ts` (pure: data in, sentences out), its server part and `WhatIf.tsx`.
- **IMPLEMENT**: `whatIf(db, meetingId, now): Fact[]` with `Fact { kind, text, source: SourceLine | null }`, in this fixed order. Section 8 shows the same facts.

| # | Fact | From | If nothing is known |
|---|---|---|---|
| 1 | "The attendance rule of this course is not known." | `absencesOf` | This line is **first**, before anything else |
| 2 | "You would have used 3 of 3 (your own count). After that:" and the quote | `countAbsences` with this class added, or as it is if the class is already marked. `points` and `no_limit`: the text of `countWords` instead, without "After that". | Left out if 1 applies |
| 3 | Graded or due in that class or on that day: exam, quiz, hand-in, with weight | `listTasks` for the day, `examSlot` (03a) | "Nothing graded or due that day is known." |
| 4 | "Topic: Membrane transport.", with "maybe" if not sure | `getLecture` (06b) | "The topic is not known." |
| 5 | "Catching up is planned with 60 min." | setting `catchUpMinutes` (07b) | - |
| 6 | "Midterm 2 is on Mon Oct 12, 4 days later." | The next exam within 14 days after the class | "No exam within two weeks after it is known." |

- **IMPLEMENT**: no summary, no score, no color for good or bad. An exam in that class comes first in line 3: "Midterm 2 is in this class."
- **GOTCHA**: "nothing is known" is not "nothing is due". The words always say *known*.
- **VALIDATE**: a class with everything, one with nothing; one already marked missed (not counted twice); a course with points; an in-class exam; unknown rule first; a test that no text of `what-if.ts` contains "skip", "safe", "go ahead", "fine", "afford", "worth it" or "you can miss" outside of a quote from the syllabus.

### Trace table
| Requirement | Task | Test |
|---|---|---|
| S7-01 assume attended, one tap, undo | 1 | Event table, undo tests |
| S7-02 past classes, several at once | 1 | Sick range |
| S7-03 ask once a week | 5 | Weekly tests |
| S7-04 count by the course's rule | 2, 3 | 21 sentences, worked cases |
| S7-05 warn at one left and at the limit, penalty quoted | 4 | 1 to 4 absences |
| S7-06 the user's own count | 3 | Label test |
| S7-07 lates, separate limits for labs (S) | 2, 3 | Worked cases |
| S7-20 what if (S) | 6 | Fact table |
| S7-21 facts only, unknown first (S) | 6 | Forbidden words, order |
| Edge: no policy, or a vague one | 2, 3 | Unknown rows |
| Edge: points instead of a limit | 2, 3 | Points row |
| Edge: missed, then cancelled | 1, 3 | Event table |
| Done when: count matches a count by hand | 3; 07b, Task 9 | Worked cases; by the user |
| Done when: undo returns the count | 1, 3 | Undo tests. The plan: 07b, Task 4. |
| S7-10 to S7-19, all other edge cases and "Done when" | 07b | [Trace table there](#part-07b-catch-up) |

### Validation Commands
```bash
npm run check && npm test && npm run build && npm run test:e2e
```
New rules in `tests/architecture.test.ts`: only `src/server/attendance/` names `attendance` or `catch_up` in SQL; `countAbsences` is the only code that reads `latesPerAbsence`; `src/shared/attendance/` has no `Date.now`, `Temporal` or import from the server.

### Acceptance Criteria
- [ ] Every trace row passes, and the two-owner tests of 01b cover the new routes
- [ ] Keyboard, phone width and axe for the new screens, as in 03b, Task 7
- [ ] A class is marked missed in one tap from Today, and back in one more

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| The rule is read wrongly, and the student trusts it | Medium | High | Read from the quote, quote always beside it, doubt means unknown, one tap to correct |
| The student forgets to mark, so the count is too low | High | Medium | Weekly question, "your own count", list of the marked days beside it |
| "What if" is taken as permission | Medium | Medium | Facts only, unknown first, forbidden words in a test |

### Notes
- **For 07b**: `markClasses` calls `openCatchUps` in the same transaction. In 07a alone that call does not exist yet.
- **For Section 8**: "skipped bio today" is `markClasses`, "can I skip stats tomorrow?" is `whatIf`. Show its facts in order, and add no sentence of your own about whether to go.
- **For Section 9**: attendance graded with points is a weight group. `listMarks` gives the days.
- **Confidence**: 9 out of 10 for marks and counting. 6 out of 10 that the patterns fit the wording of real syllabi, which is why the form is always one tap away.

## Part 07b: Catch-up
### Summary
A class marked missed in [07a](#part-07a-attendance) becomes one study block with everything in it: topic, slides, recording, reading and what is due. It is one more work item for the planner of [04a](04-planner.plan.md#part-04a-making-the-plan), placed before the next class when that costs nobody anything. Late slides attach to it and are told once. Undo takes it away and puts back what it moved. A missed exam gets the make-up rule and the professor's contact instead. This part ends with the checks that close Section 7.

### User Story
As a student, I tap "missed it", and everything I need to catch up is in my week, before the next lecture builds on it.

### Problem -> Solution
After a missed class I don't know what was covered, where it is or when to do it -> one block with the links in it, at a time that works.

### Metadata
- **Complexity**: Large (about 25 small files)
- **Source PRD**: [docs/prd/07-attendance-and-catchup.md](../prd/07-attendance-and-catchup.md): S7-10 to S7-19, all edge cases about catching up
- **Needs first**: [07a](#part-07a-attendance), [04b](04-planner.plan.md#part-04b-living-with-the-plan), [05b](05-phone-and-briefs.plan.md#part-05b-the-app-on-the-phone), [06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides)
- **Part 9 proofs**: none are assigned to Section 7

### What Section 0 decides
| Result | What changes here |
|---|---|
| 0B under 4 of 10 | `slides.status` is `not_matched`. The block shows topic, reading, tasks and the course's newest files, and nobody waits for slides (Task 5 is not built). |
| 0D: messages don't work | Tasks 4 and 5 show their news only in the app |

### UX Design
```
STUDY SCREEN                                              AFTER THE TAP
 BIO 101 catch-up: Tue Oct 6, Cell membranes              Bio, Tue Oct 6: missed. 2 of 3 used (your own count)
 Wed 3:00 - 4:00 pm    before the next class, Thu         Catch-up: Wed 3:00 pm, 60 min     [Change] [Undo]
 [ ] Look at the slides                                     Slides: maybe Ch5_final_v2.pptx  [Yes] [No]
     Maybe: Ch5_final_v2.pptx, 34 slides  [Yes] [No]        Reading: pages 112 - 130
     Other options: slides new.pdf                          [Email the professor]
 [ ] Recording, on zoom.us
 [ ] Do the reading: pages 112 - 130                      NEEDS YOU
 [ ] Get a classmate's notes                               You missed Stats midterm 1.
 [ ] Check for announcements: 1 on that day                "Make-up exams only with notice within 24 hours."
 DUE FROM THIS LECTURE  Problem set 5, Fri                  Syllabus, page 5
 NEXT CLASS             Membrane transport, Thu Oct 8       Professor A. Example, a.example@school.example
 OFFICE HOURS           "Thu 2-4, Hall 3" (syllabus)       [Copy address]  [Draft an email]  [OK]
 2 of 3 absences used (your own count)
```
| Touchpoint | Behavior |
|---|---|
| Study screen, block panel | The catch-up part stands where 05b left room for tools |
| Today, morning brief, "Block starting" | "Bio catch-up", like every other block |
| Needs you | `old_catch_up`, `missed_exam`, and `plan_catch_up` if the switch says ask |
| Course page | "Not caught up": open and dropped ones, with [Plan it again] |

### Mandatory Reading
[Part 07a](#part-07a-attendance), all of it. [Part 04a](04-planner.plan.md#part-04a-making-the-plan): MAKE_PLAN, STUDY_BLOCK, Tasks 3 to 5. [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan): REPLAN_PATTERN, Tasks 2, 4. [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages): MESSAGE_KIND, Task 5. [Part 05b](05-phone-and-briefs.plan.md#part-05b-the-app-on-the-phone): STUDY_VIEW, Tasks 3, 4. [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides): LECTURE_VIEW, Task 7.

### External Documentation
No external research needed. Everything here is our own rules on our own data.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: MIGRATION_PATTERN, REPOSITORY_PATTERN, ACTIVITY_PATTERN, JOB_PATTERN, TEST_STRUCTURE (01a), QUESTION_CONTRACT (02b), MAKE_PLAN (04a), REPLAN_PATTERN (04b), MESSAGE_KIND (05a), LECTURE_VIEW (06b), ATTENDANCE (07a). This plan adds two, also **planned, not yet real code**.

#### CATCH_UP
```sql
CREATE TABLE catch_up (
  owner_id TEXT NOT NULL REFERENCES owner(id), subject_id TEXT NOT NULL,   -- a class_meeting id, or a material id (Task 7)
  subject_kind TEXT NOT NULL, course_id TEXT NOT NULL,                     -- class | video
  state TEXT NOT NULL,               -- waiting (asks mode) | open | done | dropped
  minutes INTEGER NOT NULL,
  ticks TEXT NOT NULL,               -- JSON list of finished steps
  slides TEXT NOT NULL,              -- missing | arrived | not_awaited
  slides_at TEXT, keep_until TEXT, seen_at TEXT, opened_at TEXT NOT NULL,
  PRIMARY KEY (owner_id, subject_id),
  FOREIGN KEY (owner_id, course_id) REFERENCES course(owner_id, id)
) STRICT;
```
```ts
// src/server/attendance/catch-up.ts - the only code that touches catch_up
export function openCatchUps(db: OwnerDb, subjects: { id: string; kind: "class" | "video" }[], now: Date): void;
export function listCatchUps(db: OwnerDb, filter: { courseId?: string; state?: CatchUpState }, now: Date): CatchUp[];   // Section 10 reads this
export interface CatchUp { subjectId: string; subjectKind: "class" | "video"; courseId: string; state: CatchUpState; minutes: number;
  classStartsAt: string; classEndsAt: string; earliest: string; target: string | null; deadline: string; deadlineIs: "two_weeks" | "exam" | "kept" }
export function getCatchUp(db: OwnerDb, subjectId: string, now: Date): CatchUpView | null;       // Task 3
export function setCatchUpMinutes(db: OwnerDb, subjectId: string, minutes: number): void;
export function setCatchUpState(db: OwnerDb, subjectId: string, state: CatchUpState): void;
```
A class catch-up counts only while its mark in `listMarks` (07a) is `missed` or `excused`. So removing the mark is enough to make it vanish, and nothing has to be deleted. `openCatchUps`, `setCatchUpMinutes`, `setCatchUpState`, a new `keep_until` and their undo announce the area `attendance`, so dropping, keeping, [Plan it again] and a ticked video ask for a plan too, not only `markClasses`.

#### WISHED_PLAN
```ts
// src/shared/planner/plan-with-wishes.ts - pure. A thin step around makePlan (04a), which stays as it is.
export interface Wishes { wishDeadline?: number; series?: string; place?: number }        // three optional fields on WorkItem
export function planWithWishes(input: PlanInput): PlanOutput;
```
`wishDeadline`: "finished by then, if it costs nobody anything". `series` and `place`: these items belong in this order. `makeAndSavePlan`, `findChoices` and `pullForward` call it instead of `makePlan`. Without wishes the result is the same.

### The whole path, from the tap to the phone
| # | Step | Contract | Proof |
|---|---|---|---|
| 1 | [Missed it] on Today sends `POST /api/attendance { meetingIds, mark: "missed" }` | 07a, Task 1 | Route test |
| 2 | One transaction: mark, `openCatchUps`, activity with undo, `announceChange` `attendance` | ATTENDANCE, CATCH_UP | Both rows or none |
| 3 | The planner's handler writes `plan_request`. The hook in `app.ts` runs `replanIfNeeded` before the answer is sent. | REPLAN_PATTERN | One `plan_run` |
| 4 | `collectWork` adds `catchup:<meetingId>`; `planWithWishes` finds the time; `study_block` is saved with `work_key`, `course_id`, no `task_id`; area `plan` is announced | MAKE_PLAN, STUDY_BLOCK | Worked examples |
| 5 | The page asks `GET /api/catch-ups?ids=` and shows time, slides and count. After 5 seconds on screen it sends `POST /api/catch-ups/seen`. | CATCH_UP | Playwright |
| 6 | Each minute `notify-job` collects. 10 minutes after the mark, not seen: one message. | MESSAGE_KIND | Fake ntfy |
| 7 | On the day: brief, "Block starting" with [Material] on the slides, study screen with the parts of Task 3 | `linksForBlock`, STUDY_VIEW | Whole-app test |

If planning fails in step 3, the mark stays and the page says "Marked. The plan could not be updated yet" (04b, Task 1).

### Files to Change
| File | Action | Justification |
|---|---|---|
| `src/server/core/migrations/0013-catch-up.sql` | CREATE | `catch_up` |
| `src/shared/planner/`: `plan-with-wishes.ts`; `plan-types.ts`, `describe-block.ts`, `find-choices.ts`, `pull-forward.ts` | CREATE; UPDATE | WISHED_PLAN and its callers; words for catch-up blocks |
| `src/server/planner/`: `work-store.ts`; `collect-work.ts`, `save-plan.ts`, `block-actions.ts`, `planner-questions.ts` | CREATE; UPDATE | Work without a task |
| `src/shared/attendance/`: `catch-up-moments.ts`, `draft-email.ts` | CREATE | Pure rules |
| `src/server/attendance/`: `catch-up.ts`, `catch-up-view.ts`, `late-slides.ts`, `old-catch-ups.ts`, `missed-exam.ts`, `videos.ts`, `kinds/catch-up.ts`, `kinds/late-slides.ts`; `marks.ts`, `routes.ts` | CREATE; UPDATE | Behavior |
| `src/server/sources/list-announcements.ts` | CREATE | Title, address and day of a course's announcements (S7-12) |
| `src/shared/knowledge/office-days.ts`; `src/server/notify/kinds/chance.ts` | CREATE; UPDATE | The weekday reader of 05a, Task 7, now used twice |
| `src/server/study/study-view.ts`, `src/shared/study/study-view.ts`, `src/server/materials/block-links.ts`, `src/server/core/settings.ts` | UPDATE | `catchUp` in the view; a video's own link; `catchUpMinutes`, `addCatchUps` |
| `src/web/attendance/`: `CatchUpPart.tsx`, `CatchUpResult.tsx`, `MissedExam.tsx`, `EmailDraft.tsx`, `NotCaughtUp.tsx` | CREATE | Screens |
| `tests/server/attendance/`, `tests/shared/planner/plan-with-wishes.test.ts`, `tests/e2e/section-7.spec.ts` | CREATE | Tests |

### NOT Building
- Section 7 has no L items. Practice questions in the block come with S10-25.
- A second scheduler, or a special place for catch-ups in the planner's rules.
- Learning how long catch-ups take: 60 minutes, changed by hand.
- Sending email, `mailto:` links, storing drafts, or writing them with AI.
- Asking classmates for notes. The checklist only reminds.

### Step-by-Step Tasks

#### 07b, Task 1: From the mark to a work item (S7-10, S7-14, S7-15)
- **ACTION**: Write migration `0013`, `catch-up.ts`, `catch-up-moments.ts` (pure), `work-store.ts`, and extend `markClasses` and `collectWork`.
- **MIRROR**: CATCH_UP, MIGRATION_PATTERN
- **IMPLEMENT**, who gets one: `missed` and `excused` (the lecture was missed either way). `late` doesn't. None for a class replaced by an exam (Task 6), a class more than 14 days ago, or one before an exam that is already over: "Only counted. It is more than two weeks ago." Marking again after an undo opens it again.
- **IMPLEMENT**, the work item, all from `catch-up-moments.ts`:

| Field | Value |
|---|---|
| `key` | `catchup:<subjectId>` |
| `need` | `minutes`, minus time already spent on answered blocks (as 04a, Task 3) |
| `earliest` | End of the missed class, so a coming class that is marked now can't be caught up before it was held |
| `calmFrom` | 0 |
| `deadline` | The first of: end of the 14th day after the class; start of the course's next exam. Or `keep_until` (Task 5). |
| `target` | Start of the course's first class after now, and after the missed one, that is on and not marked missed, or `deadline` if that is earlier or there is none |
| `wishDeadline` | The same as `target` |
| `weight`, `spread`, `isHeavy` | 3 (like an assignment, 04a), `any`, `need` of 60 or more |
| `series`, `place` | The course; the start of the missed class |

- **IMPLEMENT**, `work-store.ts`: 04b's answers and questions change an estimate or finish work. For `task:` they write facts as before; for `catchup:` they call `setCatchUpMinutes` or `setCatchUpState`. One `switch`, three functions: `readWork`, `setWorkMinutes`, `finishWork(key, "done" | "dropped")`. "Done" on the last block closes the catch-up. No `time_sample` is written.
- **IMPLEMENT**, words: title "Bio catch-up", purpose "Tue Oct 6, Cell membranes", or "Tue Oct 6 lecture" without a topic. `reasonText`: "Before the next class, Thu Oct 8", or "No time was free before the next class".
- **IMPLEMENT**, `addCatchUps: "asks"`: the state is `waiting`, and `plan_catch_up:<subjectId>` asks "Plan 60 min to catch up on Bio, Tue Oct 6?" [Plan it] [No].
- **GOTCHA**: `study_block` needs no new column. `work_key` says which class it is, and `course_id` is filled.
- **VALIDATE**: missed, excused, late; 15 days ago; a class of last week whose next class is over too (`target` is the coming one); every row of the table; "more time", "didn't do it" twice, [Shorten], [Drop it] and `old_work` on a catch-up; the pieces of a split one; unfollowed course (gone from the plan, back when followed).

#### 07b, Task 2: Before the next class, in order (S7-11, S7-14)
- **ACTION**: Build `plan-with-wishes.ts`.
- **MIRROR**: WISHED_PLAN, MAKE_PLAN
- **IMPLEMENT**:
```
best = makePlan(input)                                    the plan with the real deadlines
for each item with a wishDeadline in the future, that has no block yet; soonest wish first, at most 8:
    all its minutes already stand before the wish -> treat the wish as its deadline, next item
    trial = makePlan(input, with the wish as this item's deadline)
    no item is short by more than in best -> best = trial, keep it so
then, within each series: two blocks of equal length in the wrong order change places,
    if one of them is new, neither is pinned or frozen, and both stay inside earliest and deadline
```
- **Why only without a block yet**: a catch-up that stands somewhere is not moved for comfort (04a: move little). If its block goes away, it gets the try again.
- **Why the loose deadline stays the real one**: an overfull week must not say "Bio catch-up does not fit" when next week has room. If nothing is free before the next class, step d of 04a takes the earliest day after it. If two weeks have no room, it is short like all other work, and 04b's `does_not_fit` asks.
- **Tried** with the throwaway planner of 04a, on 10,000 generated weeks, a third of them overfull, with 30,000 catch-ups in two courses:

| Question | Result |
|---|---|
| Finished before the next class | 18,976, against 16,421 without the wish. For many of the others there was no room at all. |
| Another item gets less time than without the wish | Never |
| Rules 1 to 5 and 12 of 04a broken | Never |
| An item is planned for 25 minutes or more beyond its need | 4 weeks, against 5 without the wish. It comes from 04a (no block under 25), and nothing is lost. |
| Planning again with nothing changed moves something | Never |
| Blocks of other work that move | 6.4% of them, against 4.4% without the wish |
| Two of one course in the wrong order (different lengths, or frozen) | About 6% of pairs, against 17% with neither wish nor exchange |
| Slowest plan | 143 ms for up to 6 plans |

- **IMPLEMENT**, rule 13 of 04a becomes "under 500 ms with wishes".
- **Worked examples**, on example 1 of 04a (Bio Mon and Wed 10:00 to 11:15). All were run:

| Case | Result |
|---|---|
| Mon Oct 5 missed, tapped Mon 1:00 pm, first chem block done | Tue Oct 6, 1:10 to 2:10 pm, ten minutes after the reading. Nothing else moves. |
| Wed Sep 30 missed, said on Sun Oct 4, 6 pm. Next class Mon 10:00. | Mon 8:00 to 9:00 am: 120 + 60 = 180, the limit of that day |
| Mon Sep 28 and Wed Sep 30 missed, same moment | Sep 28: Sun 6:15 pm. Sep 30: Mon 8:00 am. In order, both before the next class. |
| Sick Mon to Wed, days cleared, said Mon 8:00 am. Bio twice, Stats once; lab report and midterm still to do. | Stats (next class Thu 11:00): Thu 8:00 am. Bio Mon: Sun 2:30 pm. Bio Wed: Mon 8:00 am, before class. |

- **GOTCHA**: a trial is a whole plan, so its rules hold by themselves. Never take only the block out of it.
- **VALIDATE**: the examples; `random-week.ts` with 1 to 5 catch-ups, all rules of 04a, "nobody shorter", "planning again changes nothing"; a week without wishes gives exactly `makePlan`; remove the condition "no item is short by more" and see the test fail.

#### 07b, Task 3: What is in the block (S7-10, S7-12, S7-13, S7-17, S7-18)
- **ACTION**: Build `catch-up-view.ts`, `list-announcements.ts` and `CatchUpPart.tsx`.
- **MIRROR**: LECTURE_VIEW, STUDY_VIEW
- **IMPLEMENT**, `getCatchUp` works everything out when it is read, so a late file or a new answer is there at once:

| Part | From | If missing |
|---|---|---|
| Topic | `getLecture().topic`, "maybe" if not sure | "The topic is not known." |
| Slides | `slides`: confirmed, or likely as "Maybe:" with [Yes] [No] and the other options (S7-10, PRD step 6) | `not_found`: "Not posted yet. The app keeps looking and tells you once." `no_slides`: "This course posts none." `not_matched`: the course's 3 newest files, "not matched to a class" |
| Recording | `recordings`, "Maybe:" too if likely. The length is not known and not shown. | Left out |
| Reading | `reading`, with pages | Left out |
| Due from this lecture | `tasks`, with day | Left out |
| That day | `listTasks` due that day; `listAnnouncements` posted that day, title and link; an exam, quiz or hand-in in that class | "Nothing announced or due that day is known." |
| Next class | The next class and its topic | Left out |
| Office hours | `person` with `officeHours`, word for word, and "next: Thu Oct 8" if a weekday is found, by the same reader as 05a, Task 7. The words are never interpreted further. | Left out |
| Your count | `absencesOf` (07a) | "The rule is not known" |

- **IMPLEMENT**, the checklist: look at the slides, recording, do the reading, get a classmate's notes, check for announcements. Only those that exist; the last two always. A tick is saved, has no undo entry, and never changes the plan. When all are ticked, "How did it go?" is offered.
- **IMPLEMENT**: `StudyView` gets `catchUp: CatchUpView | null`. `/api/today` gets only the block with its links, never the count (07a, Task 4).
- **GOTCHA**: announcement titles are untrusted text, shown as text. The page never shows their HTML.
- **GOTCHA**: a lab or discussion has no topic (06b). Its block has files, tasks and the checklist.
- **VALIDATE**: a lecture with everything (the PRD's example), with nothing, likely slides then [No], slides that the course never posts, a missed lab; each text; `StudyView` without a catch-up is unchanged.

#### 07b, Task 4: One message, and undo (S7-15, PRD step 4)
- **ACTION**: Build the kind `catch_up` and the "seen" route, and prove that 04b's undo works for "missed".
- **MIRROR**: MESSAGE_KIND, REPLAN_PATTERN
- **IMPLEMENT**, kind `catch_up` (rank 40, 25 words, combines, not urgent): `item` `catch_up:<subjectId>@<opened_at>`, `sendAt` 10 minutes after `opened_at`, `validUntil` the start of its first block or 12 hours later, whichever is first. No candidate if `seen_at` is set, the mark is gone, or it is done. "Bio catch-up is planned: {Tue 1:10 pm}, 60 min." Several: "Your catch-ups are planned. First: {Bio}, {Tue 1:10 pm}.", without their number, which would be an absence count. Without a place: "Bio catch-up has no time yet. Tap to see." The link goes to the study screen, or to the list. `line`: "Bio catch-up: {Tue 1:10 pm}.", for a day without room. `opened_at` changes, and `seen_at` is emptied, only when a catch-up opens or opens again, so missed changed to excused is not told twice.
- **IMPLEMENT**, "already looking": the page reports it only after the result was visible for 5 seconds (`document.visibilityState`), on PC or phone. Closed at once, or no connection for the report: the message comes.
- **IMPLEMENT**, undo of "missed", in two parts:
  - **The count** is exact, always: it is worked out from the marks (07a).
  - **The plan**: 04b, Task 2 has one rule for undoing a change. Each block of other work that this run moved, shortened, removed or added, and that still stands exactly where the run put it, goes back to what it was. Then the plan is made as usual, which checks each one again.

| Since the tap | What undo gives |
|---|---|
| Nothing else happened | The plan from before, block for block |
| Something else changed (a deadline moved, a block was done) | What this tap moved goes back where that is still possible. The later change stays. |
| A block was moved again, pinned, started or finished since | It stays as it is. The student's own hand wins. |
| The old time has passed or is now taken | That block gets a new time |
| The catch-up was already studied or started | The finished block and its minutes stay in the history. Only the unfinished one goes (S7-15). |
| The message has arrived | It can't be taken back. Its link says "You undid this. Nothing to catch up." |
| Several classes marked at once, one put back with [I was there] | A normal new plan. The others stay. |
| Marked differently since (missed, then excused) | Undo of the first is `conflict`, undo of the second gives missed |

- **Tried** in the same generated weeks: without a later change the old plan came back every time. With another deadline moved in between (6,625 weeks), 70% came out exactly as if "missed" had never been tapped, against 64% with a normal new plan. In the others the later change had already used the place. In about 6 of 1,000 an item kept some minutes more than it needs, because blocks are never cut under 25, and in 1 of the 6,625 planning once more still moved something.
- **GOTCHA**: the rule is the same for every change, not a special one for "missed". There is one way to undo a change.
- **VALIDATE**: each row; seen after 5 seconds (no message), after 2 (message), marked and undone within 10 minutes (nothing is sent), marked again (one message); missed, told, then excused (no second message); three classes at once (one message); quiet hours.

#### 07b, Task 5: Late slides, and letting go (S7-13, S7-16)
- **ACTION**: Build `late-slides.ts`, its kind, and `old-catch-ups.ts` as a job that runs each minute and writes only differences.
- **MIRROR**: CHANGE_SIGNAL, MESSAGE_KIND, QUESTION_CONTRACT
- **IMPLEMENT**, `slides` is set when the catch-up opens: `missing` if `getLecture` says `not_found`; otherwise `not_awaited`. A coming class: when it has ended.
- **IMPLEMENT**, a handler for `materials`: for each catch-up with `missing` that is open, or `done` with its class at most 14 days ago, whose lecture is now `confirmed` or `likely`: `arrived`, with the time. That happens once, by the update itself (`WHERE slides = 'missing'`). Every sync looks again by itself (06b), so nothing extra is polled.
- **IMPLEMENT**, kind `late_slides` (rank 45, 20 words, combines): `item` `late_slides:<subjectId>`, valid for 24 hours, while the mark stands, it isn't dropped and files are there. A catch-up is often done before slides that come two days late, and S7-13 promises the news then too: the link goes to the lecture page, and nothing new is planned. "Slides for Bio, Tue Oct 6 are posted." or "Slides that may be from Bio, Tue Oct 6 are posted." With a `line`, so it is in the next brief if there is no room. The block doesn't move.
- **IMPLEMENT**, `old_catch_up:<courseId>`, when the `deadline` has passed: "Two weeks have passed. Still catch up on these 2 Bio lectures?" or "The exam that covers these is over." [Drop them] [Keep them one more week]. Until it is answered they are not planned, and stand under "Not in the plan". Keep sets `keep_until`; drop sets `dropped`. Both with undo. `dropped` ones stay in `listCatchUps`, since Section 10 needs them (S10-33), and on the course page with [Plan it again].
- **IMPLEMENT**: "covers" is simply the course's next exam after the class. `covers` is free text, and guessing from it could drop a lecture the exam needs.
- **GOTCHA**: the first match was wrong and the student says [No], then the right file comes: attached, not told again. "Once" wins.
- **VALIDATE**: posted two days later (one message, first in the links); posted in two versions; likely, then confirmed (one); finished before the slides came (one message, no new block); dropped before (none); day 14 and 15; an exam on day 5; kept twice; undo of dropping.

#### 07b, Task 6: Missed exam, missed quiz (edge case)
- **ACTION**: Build `missed-exam.ts` and `MissedExam.tsx`.
- **IMPLEMENT**, when: a class is marked missed or excused and `examSlot` (03a) puts an exam or quiz into it; or [I missed this] on an exam's panel, from its start on.

| What was missed | Catch-up block | `missed_exam:<taskId>` |
|---|---|---|
| Exam instead of the class | No | Yes |
| Quiz inside a normal class | Yes | Yes |
| Exam at its own time | No | Yes |
| Online quiz or exam in a window | - | No: a missed deadline, shown as before |

- **IMPLEMENT**, shown on the page at once and first in Needs you (`relevantOn` today): the `exam_rules` policy word for word with its page. No such rule: "The syllabus says nothing about missed exams. Ask soon." Then the contact, professor first, and [Draft an email]. [OK] closes it. Undoing the mark withdraws it.
- **IMPLEMENT**: it is not a phone message of its own. The student has just tapped it, and the PRD's list of urgent messages is closed.
- **GOTCHA**: never say what will happen to the grade.
- **VALIDATE**: each row; no rule; no contact; undo; two teaching assistants and one professor.

#### 07b, Task 7: Courses with only videos (edge case)
- **ACTION**: Build `videos.ts` and its part of the weekly page (07a, Task 5).
- **IMPLEMENT**: for a followed course without any class times, the weekly question lists the recordings (06a, kind `recording`) whose `postedOn` is in these days: "Which of these have you not watched yet?" Assumed watched, like classes. A ticked one becomes a catch-up with `subject_kind` `video`: `earliest` now, `target` and `deadline` 7 and 14 days after it was posted or the next exam, `place` its day, its own link first. [Watched] on the course page ends it.
- **IMPLEMENT**: videos never count as absences.
- **GOTCHA**: a course whose times are just unknown looks the same. The page then says "No class times known. [Add them]" (03a), above the list.
- **VALIDATE**: three videos, one ticked; a course with classes and recordings (not listed); no recordings (nothing asked); a removed video.

#### 07b, Task 8: The email draft (S7-19, S)
- **ACTION**: Build `draft-email.ts` (pure) and `EmailDraft.tsx`.
- **Fixed text, no AI**: a model adds friendly reasons that aren't true, needs seconds, and there are only two letters to write.
```
Subject: Missed class on {Tuesday, October 6}, {BIO 101}
Hello {name as in the syllabus},
I missed {BIO 101} on {Tuesday, October 6}, and I am working through {the slides and the reading}.
[slides not found:  I could not find the slides for that day. Will they be posted?]
[office hours known: May I come to your office hours with questions about {Cell membranes}?]
Thank you,
[your name]
```
```
Missed exam:  I missed {Midterm 1} on {Tuesday, October 6}. The syllabus says: "{rule}". Could you tell me what my options are?
```
- **IMPLEMENT**: each piece only if it is true: no files and no reading, then "and I would like to catch up". No topic, no topic. [Copy address] [Copy subject] [Copy text] into the clipboard. The text can be edited before. It is not saved, not sent, and leaves the app only through the clipboard.
- **IMPLEMENT**, beside it: "The app gives no reason, because it doesn't know yours. Add one only if you want to."
- **GOTCHA**: the clipboard needs HTTPS or `localhost`. Both are given (05b). If it is refused, the text is selected for copying by hand.
- **VALIDATE**: each piece on and off; no name ("Hello,"); a test that no draft contains sick, ill, sorry, emergency, family or because; `architecture.test.ts`: no `mailto:` in `src/web/attendance`.

#### 07b, Task 9: The section's proof
- **ACTION**: Write `section-7.spec.ts`: real server, moving clock, fake Canvas (01b), fake ntfy (05a), no internet.
- **IMPLEMENT**, one story, checked after each step by what the phone received, the blocks and the count:
  1. Mon Oct 5, 1:00 pm: Bio marked missed from the phone, page closed at once. Block on Tue 1:10 pm, on Today with its links, count 1 of 3. At 1:10 pm one message. Tue 1:10 pm "Block starting" with [Material].
  2. The same with Stats and the page left open: no message.
  3. No slides yet: the block says so. A sync brings `Lecture 11.pdf`: first in the links, one message, none after the next three syncs or a restart.
  4. Undo at once: same blocks with the same ids and times, same count, waiting message cancelled. Undo after a deadline moved: the table of Task 4.
  5. Sick Mon to Wed: three classes, days cleared, blocks in order, one message, one warning at the limit.
  6. Sunday: the line in the weekly message, "I missed something", one class.
  7. A missed class is cancelled by an announcement the student accepts: count down, block gone.
  8. A full week: the block after the next class, or `does_not_fit`, and no limit broken. An in-class exam: no block, rule and contact.
- **IMPLEMENT**: in all of it, no message contains an absence count, a room or a name of a person ("nothing private", 05a).
- **VALIDATE** by the user, noted in `docs/results/07-results.md` with Course A, B: one real lecture marked and its block followed: are the links right, was the phone notified, was the time sensible? The count of each real course against a count by hand. One undo.

### Trace table
| Requirement | Task | Test |
|---|---|---|
| S7-10 one block with everything | 1, 3 | PRD example |
| S7-11 before the next class | 2 | Worked examples, generated weeks |
| S7-12 announced or due that day | 3 | View rows |
| S7-13 slides not posted, notify once | 3, 5 | Story 3 |
| S7-14 several, in order, within the limit | 1, 2 | Two and three missed classes |
| S7-15 undo removes the unfinished block | 1, 4 | Undo table |
| S7-16 ask after two weeks or the exam | 5 | Day 14, exam on day 5 |
| S7-17 checklist (S) | 3 | Ticks |
| S7-18 office hours (S) | 3 | Quoted row |
| S7-19 email draft (S) | 8 | Pieces, forbidden words |
| PRD steps 1 to 6 after the tap | "The whole path", 9 | Story 1, 2 |
| PRD part 4: acts, can be switched to asks | 1 | `asks` mode |
| Edge: missed exam | 6 | Table |
| Edge: missed, then cancelled | 1; 07a, Task 1 | Story 7 |
| Edge: online or recorded courses | 7 | Video tests |
| Edge: the week is full | 2 | Story 8 |
| Done when: sensible block, working links, phone notified | 9 | Story 1; by the user |
| Done when: count matches a count by hand | 9; 07a, Task 3 | By the user |
| Done when: late slides attach and notify once | 5, 9 | Story 3 |
| Done when: undo returns plan and count | 4, 9 | Story 4 |
| S7-01 to S7-07, S7-20, S7-21 | 07a | [Trace table there](#part-07a-attendance) |

### Validation Commands
```bash
npm run check && npm test && npm run build && npm run test:e2e
PLAN_WEEKS=20000 npm test        # after each change to plan-with-wishes.ts
```
New rules in `tests/architecture.test.ts`: only `src/server/attendance/` names `catch_up` in SQL; `plan-with-wishes.ts` obeys the rules of `make-plan.ts`; no file outside `src/shared/planner` calls `makePlan`.

### Acceptance Criteria
- [ ] Every trace row passes, and the two-owner tests cover the new routes
- [ ] The four "Done when" lines in the PRD are ticked, two of them by the user
- [ ] The Section 7 row in `docs/PRD.md` part 6 is updated

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Catch-ups push the week over the edge | Medium | Medium | Ordinary work with weight 3, loose deadline, 04b's choices |
| The block holds the wrong slides | Low | High | "Maybe" with the options, confirmed only by 06b's strict rules |
| After a sick week the list is long | Medium | Medium | Spread by the daily limit, asked after two weeks, one tap to drop |
| 60 minutes is wrong | High | Low | "More time" and the setting |

### Notes
- **For Section 8**: "I'm back, plan my catch-up" needs nothing new. `listCatchUps` answers "what do I still have to catch up on?".
- **For Section 10**: S10-33 is `listCatchUps` with `open` and `dropped`, before the exam. S10-25 adds its questions to `CatchUpPart.tsx`. Work that is not a task goes through `work-store.ts`.
- **Confidence**: 8 out of 10. Placing and undo were tried on generated weeks with a throwaway planner. Whether the block really helps is known after the first missed lecture.
