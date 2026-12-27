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
| 1 | A catch-up takes 60 minutes | Yes (PRD, Section 4). Setting `catch_up_minutes`, and it can be changed on each block. |
| 2 | A catch-up may move other blocks to get a place before the next class | Yes, if no other work loses time or misses its deadline |
| 3 | The app creates catch-ups by itself | Yes, as PRD part 4 says. `add_catch_ups: "asks"` makes it ask each time. |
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
```rust
// functions: crates/engine/src/attendance/marks.rs - how every other section reads and changes attendance. Types: crates/rules/src/attendance/mark.rs
pub enum Mark { Missed, Excused, Late }
pub fn mark_classes(db: &OwnerDb, meeting_ids: &[Id], mark: Option<Mark>, now: Timestamp) -> Result<Option<Id>>;   // None: attended. Gives the activity id.
pub fn list_marks(db: &OwnerDb, filter: &MarkFilter) -> Result<Vec<MarkedClass>>;   // { course_id, from, to }. Only those that count now
pub struct MarkedClass { pub meeting: ClassMeeting, pub mark: Mark, pub marked_at: Timestamp }
```
`list_marks` joins the table with `list_meetings` and leaves out a mark whose class is cancelled, no longer there, or now on another day than `class_on`. The row stays, so putting the class back brings the mark back. `Change` (03a) gets the area `attendance`, announced by `mark_classes` and its undo.

#### ABSENCE_RULE
```rust
// crates/rules/src/attendance/absence_rule.rs - stored in the course's `policy` entry of type "absence" (02b), as details.absence_rule
pub struct AbsenceRule {
    pub mode: RuleMode,                                  // Limit | Points | NoLimit | Unknown. NoLimit: the student said there is none
    pub groups: Vec<AllowedGroup>,                       // { kinds, allowed }. allowed: how many may be missed WITHOUT a penalty
    pub lates_per_absence: Option<u32>,                  // None: lates don't count
    pub do_excused_count: bool,
}
pub fn read_absence_rule(text: &str) -> (AbsenceRule, Vec<Assumed>);   // Assumed: Excused | Kinds. Task 2
// crates/rules/src/attendance/count_absences.rs - pure. The only place where absences are counted.
pub fn count_absences(rule: &AbsenceRule, marks: &[(MeetingKind, Mark)]) -> Vec<GroupCount>;
pub struct GroupCount { pub kinds: Vec<MeetingKind>, pub missed: u32, pub excused: u32, pub lates: u32,
    pub used: u32, pub lates_over: u32, pub allowed: Option<u32>, pub left: Option<i32>,
    pub state: CountState }                              // NoLimitKnown | Ok | OneLeft | Reached | Over
pub fn count_words(count: &GroupCount, held: u32, mode: RuleMode) -> String;   // always ends with "(your own count)"
// crates/engine/src/attendance/absences.rs
pub fn absences_of(db: &OwnerDb, course_id: &Id, now: Timestamp) -> Result<Absences>;
    // { words, counts, rule, read_by: You | App | None, sources }
```

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/migrations/0012-attendance.sql` | CREATE | `attendance` |
| `crates/rules/src/attendance/`: `mark.rs`, `absence_rule.rs`, `read_absence_rule.rs`, `count_absences.rs`, `what_if.rs` | CREATE | Pure rules |
| `crates/engine/src/attendance/`: `marks.rs`, `absences.rs`, `attendance_questions.rs`, `weekly_question.rs`, `what_if.rs`, `routes.rs` | CREATE | Behavior |
| `crates/engine/src/core/changes.rs`, `crates/engine/src/app.rs`, `crates/rules/src/knowledge/field_schemas.rs` | UPDATE | Area `attendance`; wiring; `absence_rule` in the `policy` schema |
| `crates/engine/src/knowledge/questions.rs`, `src/web/course/QuestionCard.tsx` | UPDATE | An option may open a page of the app (`path`, 02b) |
| `src/web/attendance/`: `MissedButton.tsx`, `ClassMarks.tsx`, `MarkSeveral.tsx`, `Absences.tsx`, `AbsenceRuleForm.tsx`, `WhatIf.tsx` | CREATE | Screens |
| `src/web/calendar/TodayPage.tsx`, `MeetingPanel.tsx`, `src/web/materials/LecturePage.tsx`, `src/web/course/CoursePage.tsx`, `src/web/planner/DayButtons.tsx` | UPDATE | Where they appear |
| `tests/rules/attendance/`, `tests/engine/attendance/` | CREATE | Tests |

### NOT Building
- Section 7 has no L items.
- Catch-up blocks, their messages, the email and missed exams: [07b](#part-07b-catch-up).
- Reading attendance from Canvas or any roll-call tool. The count is the user's own.
- Guessing that a class was missed, from the phone's place or from silence.
- The effect of attendance points on the grade (Section 9).

### Step-by-Step Tasks

#### 07a, Task 1: Marking classes (S7-01, S7-02)
- **ACTION**: Write migration `0012`, `marks.rs`, the routes, `MissedButton.tsx`, `ClassMarks.tsx` and `MarkSeveral.tsx`.
- **MIRROR**: ATTENDANCE, ACTIVITY_PATTERN, SERVICE_AND_ROUTE_PATTERN
- **IMPLEMENT**: `POST /api/attendance` takes `{ meeting_ids, mark }`, 1 to 100 ids. One transaction: all or nothing, one activity entry ("Marked 3 classes missed, Mon Oct 5 to Wed Oct 7"), one undo. The same mark again changes nothing and writes no entry. `attended` deletes the row.
- **IMPLEMENT**, "cancelled" is not a mark. It calls `change_meeting` (03a) with `because` "You said it was cancelled". So the calendar, the topics (06b) and the free time follow, and there is one truth about cancelled classes.
- **IMPLEMENT**, what may be marked: any class of the term that has started, and coming ones up to 14 days ahead ("sick Monday to Wednesday", said on Monday). "Late" only after the start. A cancelled class is refused with `class_cancelled`.
- **IMPLEMENT**, several at once: from, to, courses. The list shows the classes really held, ticked by the student, and one mark for all. "I was sick: clear my study blocks too" also calls `clear_days` (04b) for those of the days that are today or later. These are two entries in Activity, and [Undo] on the page undoes both.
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
- **ACTION**: Build `read_absence_rule.rs` (pure), `AbsenceRuleForm.tsx`, and the question `absence_rule`.
- **MIRROR**: ABSENCE_RULE, FACT_MODEL (02b)
- **IMPLEMENT**: the AI has already copied the policy (02a). Code reads the number out of the **quote**, never out of the AI's own `limit`: that field can't tell "more than 3" from "3 or more". First the sentence about lates is taken out, then these patterns, numbers as digits or words:

| Wording | `allowed` |
|---|---|
| "up to 3", "no more than 3", "may miss 3", "3 absences are allowed", "maximum of 3" | 3 |
| "more than 3", "after 3 absences", "beyond 3", "after the third" | 3 |
| "3 or more", "3 absences will result in", "the third absence results in" | **2** |
| "two lates count as one absence" | `lates_per_absence` 2 |
| "unexcused", "excused absences do not count" / "for any reason", "excused or not" | `do_excused_count` false / true. Neither: false, and "assumed" |
| "lab" or "lecture" next to the number | A group of its own |
| No number, but points or a percentage of the grade | `points` |

- **IMPLEMENT**, when in doubt it is `unknown`: two different numbers for the same kind; a number that no pattern used, unless it belongs to a percentage, points or a letter grade; "80% of all classes"; "two weeks of class"; "attendance is expected".
- **Tried** with a throwaway JavaScript version on 21 sentences we made up: 11 give the right limit, 1 is points, 9 are unknown, none gives a wrong number. "3 lecture absences and 1 lab absence" first lost the lab, which is why left-over numbers now mean unknown. Real syllabi will bring new wordings, and those end as unknown.
- **IMPLEMENT**, the form: "How many can you miss without a penalty?" with the quote above it; lecture and lab together or apart; lates; excused; "It is graded with points"; "There is no limit". For a percentage it helps: "This course has 28 classes. 80% means 5 can be missed." The number is filled in only on a tap, since the classes may still change.
- **IMPLEMENT**, [Right] and [Change] store the entry as the student's value with `set_user_value`, or `add_course_entry` if the course has no policy entry. So undo works, no sync overwrites it, and a new syllabus that says something else asks (02b, `source_changed`).
- **IMPLEMENT**, `absence_rule:<course_id>`, asked once, at the first mark in a course whose rule is `unknown`: "How many Bio classes can you miss?" with the quote if there is one. [Enter the rule] (`path`) [The syllabus doesn't say]. The second stores `unknown` as the student's value, so it is not asked again.
- **GOTCHA**: a policy in conflict (syllabus against Canvas page) already asks through 02b. Until then `Chosen.value` is used, as everywhere.
- **VALIDATE**: the 21 sentences as a table test; an unconfirmed rule shows "as the app read it"; a confirmed one survives a sync and a new syllabus; no policy entry.

#### 07a, Task 3: Counting (S7-04, S7-06, S7-07)
- **ACTION**: Build `count_absences.rs` (pure), `absences.rs` and `Absences.tsx`.
- **MIRROR**: ABSENCE_RULE
- **IMPLEMENT**, for each group of the rule, over the marks from `list_marks`:
```
used  = missed + (do_excused_count ? excused : 0) + (lates_per_absence ? floor(lates / lates_per_absence) : 0)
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

- **IMPLEMENT**, words: `count_words` makes them for every screen, and every text ends with "(your own count)". The page adds once: "Your professor's record decides." Coming classes that are marked count too, and are named: "including Wed Oct 7".
- **GOTCHA**: a class with an exam in it is still a class (03a keeps it in `list_meetings`). Missing it counts as an absence.
- **GOTCHA**: absences are counted when shown, never stored. So undo, a cancelled class or a corrected rule can't leave a wrong number behind.
- **VALIDATE**: each case; a test that reads every text of the area and fails on a count without "your own count"; by the user: the count of each real course against a count by hand (07b, Task 9).

#### 07a, Task 4: Warnings (S7-05)
- **ACTION**: Build `attendance_questions.rs`.
- **MIRROR**: QUESTION_CONTRACT, CHANGE_SIGNAL
- **IMPLEMENT**: at once on the page after the tap, and as a question `absence_limit:<course_id>:<kinds>`, with the penalty as evidence, word for word with its page:

| State | Text |
|---|---|
| `one_left` | "Bio: 2 of 3 absences used, one left (your own count)." |
| `reached` | "Bio: all 3 absences are used (your own count). The next one has this effect:" |
| `over` | "Bio: 4 absences, 3 are allowed (your own count)." |

- Options: [OK] and [That's not the rule] (`path` to the form). `evidence_hash` is state and `used`, so each step is told once. It is asked and withdrawn by a handler for `attendance`, `meetings` and `course`, and expires at the end of the term.
- **IMPLEMENT**: never on the phone's lock screen, because no message may contain an absence count (05a). `/api/today` contains no count either, because the phone keeps that answer (05b). The line after a tap comes from its own request, and the question is `is_private` (02b), so it is counted on Today but never its `first_question`.
- **GOTCHA**: no quote for the penalty: "The syllabus says nothing about what happens then", never an invented penalty.
- **VALIDATE**: 1, 2, 3, 4 absences one after the other; undo withdraws the question; a class that is cancelled later; both groups of a lab rule; `/api/today` searched for a marked count, with `absence_limit` as the only open question.

#### 07a, Task 5: The weekly question (S7-03)
- **ACTION**: Build `weekly_question.rs` and a small message kind.
- **MIRROR**: JOB_PATTERN, MESSAGE_KIND
- **IMPLEMENT**: at `weekly_plan_at` (Sunday 6 pm) one question with the fixed key `missed_week`: "Did you miss any class this week?" [I was at all of them] [I missed something] (`path`: the list of Task 1, filled with these days). The days go from the last answer to now, at most 14. No class was held: no question. Classes that are already marked are shown as marked. It expires after 7 days. No answer means attended, as always.
- **IMPLEMENT**, the message: `register_message_kind` with kind `missed_week`, whose candidate has `form: "line"`, `goes_to: "weekly"`, `item` `missed_week@<day>`, `send_at` one hour before `weekly_plan_at`, `valid_until` 10 pm, and the line "Did you miss any class? Tap to say." So it adds no message, and the limits of 05a hold. If the weekly plan is switched off, the question is still in Needs you. The page that the weekly message opens shows the open `missed_week` card on top, so "Tap to say" is true.
- **IMPLEMENT**: only while the question is open or about to open. If all classes of the week were marked by hand already, it still asks, since another one may be missing.
- **IMPLEMENT**, courses without class times: the same page lists their new recordings (07b, Task 7).
- **GOTCHA**: the weekly message has room for 39 words. The line has 8, and the first text of 05a about 10.
- **GOTCHA**: the line names no course and no number.
- **VALIDATE**: a week with classes, in a break (nothing), three weeks away (one question, 14 days); answered on Sunday, asked again next Sunday; PC off on Sunday (the line waits at ntfy with the weekly message, the question appears after waking); the test "nothing private" of 05a.

#### 07a, Task 6: "What if I miss this one?" (S7-20, S7-21, both S)
- **ACTION**: Build `crates/rules/src/attendance/what_if.rs` (pure: data in, sentences out), its engine part and `WhatIf.tsx`.
- **IMPLEMENT**: `what_if(db, meeting_id, now)` gives a list of `Fact { kind, text, source: Option<SourceLine> }`, in this fixed order. Section 8 shows the same facts.

| # | Fact | From | If nothing is known |
|---|---|---|---|
| 1 | "The attendance rule of this course is not known." | `absences_of` | This line is **first**, before anything else |
| 2 | "You would have used 3 of 3 (your own count). After that:" and the quote | `count_absences` with this class added, or as it is if the class is already marked. `points` and `no_limit`: the text of `count_words` instead, without "After that". | Left out if 1 applies |
| 3 | Graded or due in that class or on that day: exam, quiz, hand-in, with weight | `list_tasks` for the day, `exam_slot` (03a) | "Nothing graded or due that day is known." |
| 4 | "Topic: Membrane transport.", with "maybe" if not sure | `get_lecture` (06b) | "The topic is not known." |
| 5 | "Catching up is planned with 60 min." | setting `catch_up_minutes` (07b) | - |
| 6 | "Midterm 2 is on Mon Oct 12, 4 days later." | The next exam within 14 days after the class | "No exam within two weeks after it is known." |

- **IMPLEMENT**: no summary, no score, no color for good or bad. An exam in that class comes first in line 3: "Midterm 2 is in this class."
- **GOTCHA**: "nothing is known" is not "nothing is due". The words always say *known*.
- **VALIDATE**: a class with everything, one with nothing; one already marked missed (not counted twice); a course with points; an in-class exam; unknown rule first; a test that no text of `what_if.rs` contains "skip", "safe", "go ahead", "fine", "afford", "worth it" or "you can miss" outside of a quote from the syllabus.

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
New rules in `tests/architecture.rs`: only `crates/engine/src/attendance/` names `attendance` or `catch_up` in SQL; `count_absences` is the only code that reads `lates_per_absence`.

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
- **For 07b**: `mark_classes` calls `open_catch_ups` in the same transaction. In 07a alone that call does not exist yet.
- **For Section 8**: "skipped bio today" is `mark_classes`, "can I skip stats tomorrow?" is `what_if`. Show its facts in order, and add no sentence of your own about whether to go.
- **For Section 9**: attendance graded with points is a weight group. `list_marks` gives the days.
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
```rust
// crates/engine/src/attendance/catch_up.rs - the only code that touches catch_up
pub fn open_catch_ups(db: &OwnerDb, subjects: &[CatchUpSubject], now: Timestamp) -> Result<()>;   // { id, kind: Class | Video }
pub fn list_catch_ups(db: &OwnerDb, filter: &CatchUpFilter, now: Timestamp) -> Result<Vec<CatchUp>>;   // Section 10 reads this
pub struct CatchUp { pub subject_id: Id, pub subject_kind: SubjectKind, pub course_id: Id, pub state: CatchUpState, pub minutes: u32,
    pub class_starts_at: Timestamp, pub class_ends_at: Timestamp, pub earliest: Timestamp, pub target: Option<Timestamp>,
    pub deadline: Timestamp, pub deadline_is: DeadlineReason }                                    // TwoWeeks | Exam | Kept
pub fn get_catch_up(db: &OwnerDb, subject_id: &Id, now: Timestamp) -> Result<Option<CatchUpView>>;   // Task 3
pub fn set_catch_up_minutes(db: &OwnerDb, subject_id: &Id, minutes: u32, now: Timestamp) -> Result<()>;
pub fn set_catch_up_state(db: &OwnerDb, subject_id: &Id, state: CatchUpState, now: Timestamp) -> Result<()>;
```
A class catch-up counts only while its mark in `list_marks` (07a) is `missed` or `excused`. So removing the mark is enough to make it vanish, and nothing has to be deleted. `open_catch_ups`, `set_catch_up_minutes`, `set_catch_up_state`, a new `keep_until` and their undo announce the area `attendance`, so dropping, keeping, [Plan it again] and a ticked video ask for a plan too, not only `mark_classes`.

#### WISHED_PLAN
```rust
// crates/rules/src/planner/plan_with_wishes.rs - pure. A thin step around make_plan (04a), which stays as it is.
// WorkItem gets three optional fields: wish_deadline: Option<i64>, series: Option<String>, place: Option<u32>
pub fn plan_with_wishes(input: &PlanInput) -> PlanOutput;
```
`wish_deadline`: "finished by then, if it costs nobody anything". `series` and `place`: these items belong in this order. `make_and_save_plan`, `find_choices` and `pull_forward` call it instead of `make_plan`. Without wishes the result is the same.

### The whole path, from the tap to the phone
| # | Step | Contract | Proof |
|---|---|---|---|
| 1 | [Missed it] on Today sends `POST /api/attendance { meeting_ids, mark: "missed" }` | 07a, Task 1 | Route test |
| 2 | One transaction: mark, `open_catch_ups`, activity with undo, `announce_change` `attendance` | ATTENDANCE, CATCH_UP | Both rows or none |
| 3 | The planner's handler writes `plan_request`. The layer in `app.rs` runs `replan_if_needed` before the answer is sent. | REPLAN_PATTERN | One `plan_run` |
| 4 | `collect_work` adds `catchup:<meeting_id>`; `plan_with_wishes` finds the time; `study_block` is saved with `work_key`, `course_id`, no `task_id`; area `plan` is announced | MAKE_PLAN, STUDY_BLOCK | Worked examples |
| 5 | The page asks `GET /api/catch-ups?ids=` and shows time, slides and count. After 5 seconds on screen it sends `POST /api/catch-ups/seen`. | CATCH_UP | Playwright |
| 6 | Each minute `notify-job` collects. 10 minutes after the mark, not seen: one message. | MESSAGE_KIND | Fake ntfy |
| 7 | On the day: brief, "Block starting" with [Material] on the slides, study screen with the parts of Task 3 | `links_for_block`, STUDY_VIEW | Whole-app test |

If planning fails in step 3, the mark stays and the page says "Marked. The plan could not be updated yet" (04b, Task 1).

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/migrations/0013-catch-up.sql` | CREATE | `catch_up` |
| `crates/rules/src/planner/`: `plan_with_wishes.rs`; `plan_types.rs`, `describe_block.rs`, `find_choices.rs`, `pull_forward.rs` | CREATE; UPDATE | WISHED_PLAN and its callers; words for catch-up blocks |
| `crates/engine/src/planner/`: `work_store.rs`; `collect_work.rs`, `save_plan.rs`, `block_actions.rs`, `planner_questions.rs` | CREATE; UPDATE | Work without a task |
| `crates/rules/src/attendance/`: `catch_up_moments.rs`, `draft_email.rs` | CREATE | Pure rules |
| `crates/engine/src/attendance/`: `catch_up.rs`, `catch_up_view.rs`, `late_slides.rs`, `old_catch_ups.rs`, `missed_exam.rs`, `videos.rs`, `kinds/catch_up.rs`, `kinds/late_slides.rs`; `marks.rs`, `routes.rs` | CREATE; UPDATE | Behavior |
| `crates/engine/src/sources/list_announcements.rs` | CREATE | Title, address and day of a course's announcements (S7-12) |
| `crates/rules/src/knowledge/office_days.rs`; `crates/engine/src/notify/kinds/chance.rs` | CREATE; UPDATE | The weekday reader of 05a, Task 7, now used twice |
| `crates/engine/src/study/study_view.rs`, `crates/rules/src/study/study_view.rs`, `crates/engine/src/materials/block_links.rs`, `crates/engine/src/core/settings.rs` | UPDATE | `catch_up` in the view; a video's own link; `catch_up_minutes`, `add_catch_ups` |
| `src/web/attendance/`: `CatchUpPart.tsx`, `CatchUpResult.tsx`, `MissedExam.tsx`, `EmailDraft.tsx`, `NotCaughtUp.tsx` | CREATE | Screens |
| `tests/engine/attendance/`, `tests/rules/planner/plan_with_wishes.rs`, `tests/e2e/section-7.spec.ts` | CREATE | Tests |

### NOT Building
- Section 7 has no L items. Practice questions in the block come with S10-25.
- A second scheduler, or a special place for catch-ups in the planner's rules.
- Learning how long catch-ups take: 60 minutes, changed by hand.
- Sending email, `mailto:` links, storing drafts, or writing them with AI.
- Asking classmates for notes. The checklist only reminds.

### Step-by-Step Tasks

#### 07b, Task 1: From the mark to a work item (S7-10, S7-14, S7-15)
- **ACTION**: Write migration `0013`, `catch_up.rs`, `catch_up_moments.rs` (pure), `work_store.rs`, and extend `mark_classes` and `collect_work`.
- **MIRROR**: CATCH_UP, MIGRATION_PATTERN
- **IMPLEMENT**, who gets one: `missed` and `excused` (the lecture was missed either way). `late` doesn't. None for a class replaced by an exam (Task 6), a class more than 14 days ago, or one before an exam that is already over: "Only counted. It is more than two weeks ago." Marking again after an undo opens it again.
- **IMPLEMENT**, the work item, all from `catch_up_moments.rs`:

| Field | Value |
|---|---|
| `key` | `catchup:<subject_id>` |
| `need` | `minutes`, minus time already spent on answered blocks (as 04a, Task 3) |
| `earliest` | End of the missed class, so a coming class that is marked now can't be caught up before it was held |
| `calm_from` | 0 |
| `deadline` | The first of: end of the 14th day after the class; start of the course's next exam. Or `keep_until` (Task 5). |
| `target` | Start of the course's first class after now, and after the missed one, that is on and not marked missed, or `deadline` if that is earlier or there is none |
| `wish_deadline` | The same as `target` |
| `weight`, `spread`, `is_heavy` | 3 (like an assignment, 04a), `any`, `need` of 60 or more |
| `series`, `place` | The course; the start of the missed class |

- **IMPLEMENT**, `work_store.rs`: 04b's answers and questions change an estimate or finish work. For `task:` they write facts as before; for `catchup:` they call `set_catch_up_minutes` or `set_catch_up_state`. One `switch`, three functions: `read_work`, `set_work_minutes`, `finish_work(key, "done" | "dropped")`. "Done" on the last block closes the catch-up. No `time_sample` is written.
- **IMPLEMENT**, words: title "Bio catch-up", purpose "Tue Oct 6, Cell membranes", or "Tue Oct 6 lecture" without a topic. `reason_text`: "Before the next class, Thu Oct 8", or "No time was free before the next class".
- **IMPLEMENT**, `add_catch_ups: "asks"`: the state is `waiting`, and `plan_catch_up:<subject_id>` asks "Plan 60 min to catch up on Bio, Tue Oct 6?" [Plan it] [No].
- **GOTCHA**: `study_block` needs no new column. `work_key` says which class it is, and `course_id` is filled.
- **VALIDATE**: missed, excused, late; 15 days ago; a class of last week whose next class is over too (`target` is the coming one); every row of the table; "more time", "didn't do it" twice, [Shorten], [Drop it] and `old_work` on a catch-up; the pieces of a split one; unfollowed course (gone from the plan, back when followed).

#### 07b, Task 2: Before the next class, in order (S7-11, S7-14)
- **ACTION**: Build `plan_with_wishes.rs`.
- **MIRROR**: WISHED_PLAN, MAKE_PLAN
- **IMPLEMENT**:
```
best = make_plan(input)                                    the plan with the real deadlines
for each item with a wish_deadline in the future, that has no block yet; soonest wish first, at most 8:
    all its minutes already stand before the wish -> treat the wish as its deadline, next item
    trial = make_plan(input, with the wish as this item's deadline)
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
- **VALIDATE**: the examples; `random_week.rs` with 1 to 5 catch-ups, all rules of 04a, "nobody shorter", "planning again changes nothing"; a week without wishes gives exactly `make_plan`; remove the condition "no item is short by more" and see the test fail.

#### 07b, Task 3: What is in the block (S7-10, S7-12, S7-13, S7-17, S7-18)
- **ACTION**: Build `catch_up_view.rs`, `list_announcements.rs` and `CatchUpPart.tsx`.
- **MIRROR**: LECTURE_VIEW, STUDY_VIEW
- **IMPLEMENT**, `get_catch_up` works everything out when it is read, so a late file or a new answer is there at once:

| Part | From | If missing |
|---|---|---|
| Topic | `get_lecture().topic`, "maybe" if not sure | "The topic is not known." |
| Slides | `slides`: confirmed, or likely as "Maybe:" with [Yes] [No] and the other options (S7-10, PRD step 6) | `not_found`: "Not posted yet. The app keeps looking and tells you once." `no_slides`: "This course posts none." `not_matched`: the course's 3 newest files, "not matched to a class" |
| Recording | `recordings`, "Maybe:" too if likely. The length is not known and not shown. | Left out |
| Reading | `reading`, with pages | Left out |
| Due from this lecture | `tasks`, with day | Left out |
| That day | `list_tasks` due that day; `list_announcements` posted that day, title and link; an exam, quiz or hand-in in that class | "Nothing announced or due that day is known." |
| Next class | The next class and its topic | Left out |
| Office hours | `person` with `office_hours`, word for word, and "next: Thu Oct 8" if a weekday is found, by the same reader as 05a, Task 7. The words are never interpreted further. | Left out |
| Your count | `absences_of` (07a) | "The rule is not known" |

- **IMPLEMENT**, the checklist: look at the slides, recording, do the reading, get a classmate's notes, check for announcements. Only those that exist; the last two always. A tick is saved, has no undo entry, and never changes the plan. When all are ticked, "How did it go?" is offered.
- **IMPLEMENT**: `StudyView` gets `catch_up: Option<CatchUpView>`. `/api/today` gets only the block with its links, never the count (07a, Task 4).
- **GOTCHA**: announcement titles are untrusted text, shown as text. The page never shows their HTML.
- **GOTCHA**: a lab or discussion has no topic (06b). Its block has files, tasks and the checklist.
- **VALIDATE**: a lecture with everything (the PRD's example), with nothing, likely slides then [No], slides that the course never posts, a missed lab; each text; `StudyView` without a catch-up is unchanged.

#### 07b, Task 4: One message, and undo (S7-15, PRD step 4)
- **ACTION**: Build the kind `catch_up` and the "seen" route, and prove that 04b's undo works for "missed".
- **MIRROR**: MESSAGE_KIND, REPLAN_PATTERN
- **IMPLEMENT**, kind `catch_up` (rank 40, 25 words, combines, not urgent): `item` `catch_up:<subject_id>@<opened_at>`, `send_at` 10 minutes after `opened_at`, `valid_until` the start of its first block or 12 hours later, whichever is first. No candidate if `seen_at` is set, the mark is gone, or it is done. "Bio catch-up is planned: {Tue 1:10 pm}, 60 min." Several: "Your catch-ups are planned. First: {Bio}, {Tue 1:10 pm}.", without their number, which would be an absence count. Without a place: "Bio catch-up has no time yet. Tap to see." The link goes to the study screen, or to the list. `line`: "Bio catch-up: {Tue 1:10 pm}.", for a day without room. `opened_at` changes, and `seen_at` is emptied, only when a catch-up opens or opens again, so missed changed to excused is not told twice.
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
- **ACTION**: Build `late_slides.rs`, its kind, and `old_catch_ups.rs` as a job that runs each minute and writes only differences.
- **MIRROR**: CHANGE_SIGNAL, MESSAGE_KIND, QUESTION_CONTRACT
- **IMPLEMENT**, `slides` is set when the catch-up opens: `missing` if `get_lecture` says `not_found`; otherwise `not_awaited`. A coming class: when it has ended.
- **IMPLEMENT**, a handler for `materials`: for each catch-up with `missing` that is open, or `done` with its class at most 14 days ago, whose lecture is now `confirmed` or `likely`: `arrived`, with the time. That happens once, by the update itself (`WHERE slides = 'missing'`). Every sync looks again by itself (06b), so nothing extra is polled.
- **IMPLEMENT**, kind `late_slides` (rank 45, 20 words, combines): `item` `late_slides:<subject_id>`, valid for 24 hours, while the mark stands, it isn't dropped and files are there. A catch-up is often done before slides that come two days late, and S7-13 promises the news then too: the link goes to the lecture page, and nothing new is planned. "Slides for Bio, Tue Oct 6 are posted." or "Slides that may be from Bio, Tue Oct 6 are posted." With a `line`, so it is in the next brief if there is no room. The block doesn't move.
- **IMPLEMENT**, `old_catch_up:<course_id>`, when the `deadline` has passed: "Two weeks have passed. Still catch up on these 2 Bio lectures?" or "The exam that covers these is over." [Drop them] [Keep them one more week]. Until it is answered they are not planned, and stand under "Not in the plan". Keep sets `keep_until`; drop sets `dropped`. Both with undo. `dropped` ones stay in `list_catch_ups`, since Section 10 needs them (S10-33), and on the course page with [Plan it again].
- **IMPLEMENT**: "covers" is simply the course's next exam after the class. `covers` is free text, and guessing from it could drop a lecture the exam needs.
- **GOTCHA**: the first match was wrong and the student says [No], then the right file comes: attached, not told again. "Once" wins.
- **VALIDATE**: posted two days later (one message, first in the links); posted in two versions; likely, then confirmed (one); finished before the slides came (one message, no new block); dropped before (none); day 14 and 15; an exam on day 5; kept twice; undo of dropping.

#### 07b, Task 6: Missed exam, missed quiz (edge case)
- **ACTION**: Build `missed_exam.rs` and `MissedExam.tsx`.
- **IMPLEMENT**, when: a class is marked missed or excused and `exam_slot` (03a) puts an exam or quiz into it; or [I missed this] on an exam's panel, from its start on.

| What was missed | Catch-up block | `missed_exam:<task_id>` |
|---|---|---|
| Exam instead of the class | No | Yes |
| Quiz inside a normal class | Yes | Yes |
| Exam at its own time | No | Yes |
| Online quiz or exam in a window | - | No: a missed deadline, shown as before |

- **IMPLEMENT**, shown on the page at once and first in Needs you (`relevant_on` today): the `exam_rules` policy word for word with its page. No such rule: "The syllabus says nothing about missed exams. Ask soon." Then the contact, professor first, and [Draft an email]. [OK] closes it. Undoing the mark withdraws it.
- **IMPLEMENT**: it is not a phone message of its own. The student has just tapped it, and the PRD's list of urgent messages is closed.
- **GOTCHA**: never say what will happen to the grade.
- **VALIDATE**: each row; no rule; no contact; undo; two teaching assistants and one professor.

#### 07b, Task 7: Courses with only videos (edge case)
- **ACTION**: Build `videos.rs` and its part of the weekly page (07a, Task 5).
- **IMPLEMENT**: for a followed course without any class times, the weekly question lists the recordings (06a, kind `recording`) whose `posted_on` is in these days: "Which of these have you not watched yet?" Assumed watched, like classes. A ticked one becomes a catch-up with `subject_kind` `video`: `earliest` now, `target` and `deadline` 7 and 14 days after it was posted or the next exam, `place` its day, its own link first. [Watched] on the course page ends it.
- **IMPLEMENT**: videos never count as absences.
- **GOTCHA**: a course whose times are just unknown looks the same. The page then says "No class times known. [Add them]" (03a), above the list.
- **VALIDATE**: three videos, one ticked; a course with classes and recordings (not listed); no recordings (nothing asked); a removed video.

#### 07b, Task 8: The email draft (S7-19, S)
- **ACTION**: Build `draft_email.rs` (pure) and `EmailDraft.tsx`.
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
- **GOTCHA**: the clipboard needs a page that counts as secure. The phone has HTTPS (05b). The window's own address ends in `localhost`, which should count too: **unverified**, one of the real-window checks. If it is refused, the text is selected for copying by hand.
- **VALIDATE**: each piece on and off; no name ("Hello,"); a test that no draft contains sick, ill, sorry, emergency, family or because; `architecture.rs`: no `mailto:` in `src/web/attendance`.

#### 07b, Task 9: The section's proof
- **ACTION**: Write `section-7.spec.ts`: `test-app` with a moving clock, fake Canvas (01b), fake ntfy (05a), no internet.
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
PLAN_WEEKS=20000 cargo test --release -p tests --test rules planner   # after each change to plan_with_wishes.rs
```
New rules in `tests/architecture.rs`: only `crates/engine/src/attendance/` names `catch_up` in SQL; no file outside `crates/rules/src/planner` calls `make_plan`.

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
- **For Section 8**: "I'm back, plan my catch-up" needs nothing new. `list_catch_ups` answers "what do I still have to catch up on?".
- **For Section 10**: S10-33 is `list_catch_ups` with `open` and `dropped`, before the exam. S10-25 adds its questions to `CatchUpPart.tsx`. Work that is not a task goes through `work_store.rs`.
- **Confidence**: 8 out of 10. Placing and undo were tried on generated weeks with a throwaway planner. Whether the block really helps is known after the first missed lecture.
