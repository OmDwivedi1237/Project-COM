# Implementation plan: Section 9, Grades

The one plan for this section. It has 2 parts, built in this order. Finish one part, run its checks and commit before starting the next.

| Part | What works after it |
|---|---|
| [09a Knowing where you stand](#part-09a-knowing-where-you-stand) | Your real grade with the working, and what you need on the final |
| [09b Grades that help](#part-09b-grades-that-help) | A little extra time for a course below your target |

Inside a part, "this plan" means that part, and "Task 3" means that part's Task 3. A task in another part is written with its label, such as "09a, Task 3".

## Needs the user

### For part 09a
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | Does a missing item count as zero? | Yes, and the page says so beside the item. One switch for each course. |
| 2 | Are the weights, dropped scores and special rules right for each real course? | Used as reviewed in 02c. Whatever the app can't count is named on the page. |
| 3 | Letter cutoffs, if the syllabus has none | The common ones (A 93, A- 90, B+ 87, B 83, B- 80, C+ 77, C 73, C- 70, D+ 67, D 63, D- 60), labeled "common, not from your syllabus" |
| 4 | **Work out the grade of each real course by hand once**, and compare (Task 8) | Section 9 stays open until it is done |

### For part 09b
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | Extra time for courses below their target | On. One switch, `grade_push`, on the Grades page. Without a target nothing happens. |
| 2 | How much | A quarter of the item's own time, 30 to 60 minutes, for at most 3 courses, never today, and only on days that stay under three quarters of the limit |
| 3 | A message when a grade arrives | On, without the grade. It can be turned off (05a). |
| 4 | **Set a target for one real course**, look at the plan, and undo it (Task 7) | Section 9 stays open until it is done |

## Part 09a: Knowing where you stand
### Summary
One pure function turns scores, weights and rules into a grade, with whole-number fractions instead of decimals, so it gives what a careful hand calculation gives. The same function answers "what do I need?", runs the what-if, and finds out why Canvas shows something else, by trying Canvas's way one step at a time. If no reason fits, the page says "I don't know why". [09b](#part-09b-grades-that-help) lets grades guide the plan.

### User Story
As a student, I see my real grade with the working, and what I need on what is left, so that I worry about the right course.

### Problem -> Solution
Canvas shows a number that may leave out missing work or not know the weights -> the app's own number, how it was made, and why the two differ.

### Metadata
- **Complexity**: Large (about 28 small files)
- **Source PRD**: [docs/prd/09-grades.md](../prd/09-grades.md): S9-01 to S9-07, S9-10 to S9-13, all edge cases
- **Needs first**: [02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), [02c](02-course-knowledge.plan.md#part-02c-syllabus-review-hidden-deadlines-and-coverage), [03b](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add)
- **Part 9 proofs**: none are assigned to Section 9

### What Section 0 decides
| Result | What changes here |
|---|---|
| 0A: scores can't be read, or no token is allowed | Scores are typed in by hand. Everything else stays. |
| 0A: group link, totals, "left out" flags missing or named differently | Groups are found by title (Task 2). Without totals there is nothing to compare with, and the page says so. |

### UX Design
```
GRADES                                          CHEM 101                                       [Grades]
 Chem    84.2%  B    target B+   needs 90.4%     84.2%  B    based on 55% of the course
 Stats   88.8%  B+   target A-   needs 91.6%     Before any curve. Common cutoffs, not from your syllabus. [Change]
 Bio     no score yet                             Target  [ B+ ]   You need 90.4% on what is left:
 History the weights are not known  [Add]                 Midterm 3 (15%), final (25%), homework (5%)
                                                          If you get 85% on midterm 3, you need 93.1% on the rest.
                                                 Canvas shows 86.1%, most likely because it does not count
 WHAT IF  (nothing here is saved)                your missing quiz 3.
  Midterm 3   [ 85 ] of 100                      HOW IT IS WORKED OUT
  Final       [    ] of 200                       Midterms  45%   166 of 200    83.0%   midterm 3 is open
  With these: 84.6% so far, B                     Quizzes   20%   111 of 130    85.4%   quiz 3 missing, counts as 0
  Still needed for B+: 93.1%      [Clear]         Homework  10%    87 of 100    87.0%   5 more to come
                                                  Final     25%   open                              [What if]
```
| Touchpoint | Behavior |
|---|---|
| Way in | "Grades" on the Courses page, and the grade line on each course page. What is one tap away on the phone stays as it is (05b). |
| Each item in the working | Score, whose it is, [Change the score], [Doesn't count], [Excused], [Other group] |
| Today, brief, messages, phone copy | No grade, no points, no "below target" |

### Mandatory Reading
[Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link): FACT_MODEL, TASK_VIEW, Tasks 1 to 5. [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection): RECORD_SHAPE, IMPORT_PATTERN. [Part 02c](02-course-knowledge.plan.md#part-02c-syllabus-review-hidden-deadlines-and-coverage): the review of weights. [Part 01a](01-canvas-connection.plan.md#part-01a-foundation): ACTIVITY_PATTERN, SERVICE_AND_ROUTE_PATTERN. [Part 07a](07-attendance-and-catchup.plan.md#part-07a-attendance): how a rule is read from its quote.

### External Documentation
Fractions: [`num-rational`](https://docs.rs/num-rational/latest/num_rational/) with `BigInt` from `num-bigint`, checked 2026-12-27. Always reduced, no rounding, no limit on size. **Canvas facts**: only those in Section 0's table are used as known. All others are marked in Task 1 and are confirmed in 0A.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: MIGRATION_PATTERN, REPOSITORY_PATTERN, SERVICE_AND_ROUTE_PATTERN, ACTIVITY_PATTERN, TEST_STRUCTURE (01a), RECORD_SHAPE (01b), FACT_MODEL, QUESTION_CONTRACT (02b). This plan adds three, also **planned, not yet real code**.

#### GRADE_INPUT
```rust
// crates/rules/src/grades/grade_types.rs - everything the calculation needs. Numbers are text ("8.33"), never floating point.
pub struct GradeInput {
    pub scheme: Scheme,                          // Weighted | Points
    pub groups: Vec<GradeGroup>, pub items: Vec<GradeItem>,
    pub missing_is_zero: bool,
    pub final_replaces: Option<FinalReplaces>,   // { from_group_id, into_group_id }: "the final replaces the lowest midterm"
    pub cutoffs: Vec<Cutoff>, pub cutoffs_are: CutoffsAre,   // { letter, from }; Course | Common | Yours
    pub notices: Vec<Notice>,                    // what makes the result unsure, see Task 2
}
pub struct GradeGroup { pub id: String, pub name: String, pub weight: Option<String>, pub drop_lowest: u32,
    pub expected: Option<u32>, pub is_extra_credit: bool }                    // expected: "10 homeworks" in the syllabus
pub struct GradeItem { pub task_id: Id, pub title: String, pub group_id: String, pub score: Option<String>, pub possible: Option<String>,
    pub is_missing: bool, pub r#use: ScoreUse, pub is_extra_credit: bool, pub is_never_dropped: bool,   // Counts | Excused | LeftOut
    pub due_at: Option<Timestamp>, pub graded_at: Option<Timestamp>, pub from: Option<ScoreFrom> }      // You | Canvas
```

#### CALCULATE_GRADE
```rust
// crates/rules/src/grades/calculate_grade.rs - the ONE place that calculates. Pure.
pub fn calculate_grade(input: &GradeInput) -> GradeResult;                    // from what is graded so far
pub fn final_with(input: &GradeInput, share: &Fraction) -> Option<Fraction>;  // every open item gets this share
pub fn what_is_needed(input: &GradeInput, target: &str) -> Needed;
pub enum Needed {
    Need { percent: String, on: Vec<OpenItem> },        // "90.4", rounded up to 0.1, so reaching it is enough
    Safe { least: String },                             // reached even with 0 on all that is left
    NotPossible { best: String },                       // the most that is left to get
    AllIn { total: String }, CannotSay { because: String },
}
pub struct GradeResult { pub percent: Option<Fraction>, pub shown: Option<String>, pub letter: Option<String>, pub based_on: String,   // "55"
    pub groups: Vec<GroupLine>, pub dropped: Vec<Id>, pub replaced: Option<Id> }
// crates/rules/src/grades/fraction.rs
pub type Fraction = num_rational::BigRational;                               // always reduced
pub fn read_decimal(text: &str) -> Option<Fraction>;   // digits with at most one point, up to 9 digits. "1e-7" or "9/10": None.
```

#### COURSE_GRADING
```sql
CREATE TABLE course_grading (            -- the student's own choices for a course. No sync writes here.
  owner_id TEXT NOT NULL REFERENCES owner(id), course_id TEXT NOT NULL,
  kind TEXT NOT NULL,                    -- graded | pass_fail | none
  target TEXT,                           -- "B+" or "87"
  cutoffs TEXT, final_replaces TEXT,     -- JSON. Null: as read from the syllabus, or common.
  missing_is_zero INTEGER NOT NULL, credits TEXT,
  no_extra_for TEXT NOT NULL,            -- JSON list of task ids (09b)
  PRIMARY KEY (owner_id, course_id),
  FOREIGN KEY (owner_id, course_id) REFERENCES course(owner_id, id)
) STRICT;
```
```rust
// crates/engine/src/grades/course_grades.rs
pub fn set_course_grading(db: &OwnerDb, course_id: &Id, change: GradingChange, now: Timestamp) -> Result<()>;   // activity, undo, announce_change "grades".
    // The activity says "Target changed", never a letter or number: Today shows it as a plan's "Because" (04b)
pub fn grade_input_for(db: &OwnerDb, course_id: &Id) -> Result<GradeInput>;
pub fn grade_of(db: &OwnerDb, course_id: &Id) -> Result<CourseGrade>;        // result, needed, canvas number, reason. 09b and Chat read this.
// crates/engine/src/knowledge/scores.rs - the only code that reads scores from records and facts
pub fn list_scores(db: &OwnerDb, course_id: &Id) -> Result<Vec<ScoreView>>;
pub fn has_score(db: &OwnerDb, task_id: &Id) -> Result<bool>;                // from Canvas. All that messages may ask (09b).
```
Scores are **not** in `TaskView`. So Today, messages, the phone's copy and every AI job, which all read `TaskView`, have no way to hold one.

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/migrations/0015-grades.sql` | CREATE | `course_grading` |
| `crates/rules/src/sources/records.rs`, `crates/engine/src/canvas/`: `endpoints.rs`, `map_records.rs`; `tests/support/fake_canvas/` | UPDATE | Optional fields and the kind `course_total` |
| `crates/rules/src/knowledge/field_schemas.rs`, `crates/engine/src/knowledge/`: `scores.rs`, `rebuild_course.rs` | UPDATE, CREATE | Fields `score`, `score_use`, `grade_group`; `list_scores` |
| `crates/rules/src/grades/`: `fraction.rs`, `grade_types.rs`, `calculate_grade.rs`, `best_share.rs`, `what_is_needed.rs`, `show_percent.rs`, `read_cutoffs.rs`, `read_final_replaces.rs`, `explain_difference.rs`, `grade_history.rs` | CREATE | Pure rules |
| `crates/engine/src/grades/`: `course_grades.rs`, `build_input.rs`, `routes.rs`; `crates/engine/src/core/changes.rs` | CREATE; UPDATE | From records to input; `Change` area `grades` |
| `src/web/grades/`: `GradesPage.tsx`, `CourseGradePage.tsx`, `Working.tsx`, `WhatIf.tsx`, `ScoreForm.tsx`, `CutoffForm.tsx`, `GradeHistory.tsx` | CREATE | Screens |
| `src/web/course/CoursePage.tsx` | UPDATE | Grade line |
| `tests/fixtures/grades/examples.rs`, `tests/support/random_grades.rs` | CREATE | The worked examples, generated courses |

### NOT Building
- Section 9 has no L items. Predicting grades, comparing with classmates and several years are out (PRD).
- Guessing a curve, or how the professor rounds. The page says "before any curve".
- Rules beyond dropped lowest and "the final replaces the lowest midterm": dropped highest, "the lowest exam counts half", bonus for attendance. They are quoted, with "The app can't count this. The number is without it."
- Working out attendance points from `list_marks` (07a). The page shows the count beside an attendance group. The score comes from Canvas or by hand.
- Saving what-if scores. That is what keeps them apart from real ones.
- Fractions of our own, or a decimal type. Decimals can't hold a third exactly.

### Step-by-Step Tasks

#### 09a, Task 1: Scores in (S9-01, S9-06)
- **ACTION**: Write migration `0015`, extend the import, build `scores.rs`.
- **MIRROR**: MIGRATION_PATTERN, RECORD_SHAPE, FACT_MODEL
- **IMPLEMENT**, new optional fields, through the existing `import_records`. **Every Canvas name below is unverified, confirm in 0A.** One that is missing stays null and its row of the table "without it" holds.

| Ours | On | Expected Canvas field | Without it |
|---|---|---|---|
| `group_external_id` | assignment | `assignment_group_id` | Group by title |
| `left_out_of_final` | assignment | `omit_from_final_grade` | Counts |
| `grading_type` | assignment | `grading_type` | Points |
| `graded_at` | submission | `graded_at` | The day we first saw the score |
| `never_drop_external_ids` | `grade_group` | `rules.never_drop` | None |
| `current_percent`, `final_percent`, `weights_applied` | new kind `course_total` | `computed_current_score`, `computed_final_score` in the enrollment; `apply_assignment_group_weights` on the course | Nothing to compare |

- **IMPLEMENT**: `score` arrives as a number and is kept as text with `to_string()`, which gives "8.33" back. `read_decimal` turns it into 833/100. Nothing is ever added as a floating-point number.
- **IMPLEMENT**, fact fields, written with `set_user_value`, so undo, joined tasks and sync safety work as they do for dates: `score` `{ points, possible }`, `score_use` (`counts`, `excused`, `left_out`), `grade_group` (id of a `weight_group` entry). The student's value wins. If Canvas's score is new or changes after it, the new question kind `score_changed` asks "Canvas now has another score for Quiz 4. Use it?" with `is_private: true` and no number in the prompt. It is not 02b's `source_changed`, because 05a tells that one on the phone as "may have moved".
- **IMPLEMENT**, states: `excused` in Canvas is `use: excused`. "Graded" without a score is hidden: "The professor hasn't shown this score." It counts as open. Pass/fail and "complete" items count only if they have points and a score, else they are `left_out`, and listed as such. `is_missing` is Canvas's flag, or the student's [It's missing]. **Past its date without a score is not missing**: it says "No score yet".
- **GOTCHA**: `list_scores` and its routes answer with `Cache-Control: no-store`, and are not on 05b's list of what the phone keeps. Scores are never logged (01b).
- **VALIDATE**: the fake with each field present, absent and null; a corrected score through all sync stories of 02b, Task 5; two tasks joined; 8.33, 0, 10.5 of 10, and "9/10" typed (refused with a sentence).

#### 09a, Task 2: Groups, weights and rules (S9-02, S9-03)
- **ACTION**: Build `build_input.rs`, `read_cutoffs.rs`, `read_final_replaces.rs`.
- **MIRROR**: REPOSITORY_PATTERN; reading a rule from its quote as in 07a
- **IMPLEMENT**, the group of an item, first that fits: the student's choice; the entry of its Canvas group; the one `weight_group` with the same `title_parts` group; its own `weight_percent`, which makes it a group of one ("Final 25%"); none: listed under "In no group: [Choose]", and not counted.
- **IMPLEMENT**, a group whose items all have their own weights: the own weights are used if they add up to the group's and it drops nothing. Otherwise the group's weight, with a notice.
- **IMPLEMENT**, what is still to come: `expected` is higher than the items known: the missing ones are added as open, each with the middle number of points of the group ("5 more to come"). A group without any item is one open item. So a final that isn't in Canvas yet still counts as 25% to come.
- **IMPLEMENT**, notices, each with its button. The calculation goes on, unless the last column says no:

| Situation | The page says | Calculated |
|---|---|---|
| Weights in conflict (02b) | "Canvas says 20, the syllabus 25." [Answer this] | With 02b's value while unsure |
| Weights add up to 95 or 105 | "The weights add up to 95%. Worked out as if that were the whole course." [Check the weights] | Each weight divided by the sum |
| Two groups with the same `title_parts` group | "Homework and HW look like the same group." [Same] [Different] | Yes, and the sum shows it |
| Some groups have no weight | "No weight is known for Labs, so it is not counted." [Add] | Yes |
| No weights at all, or the course goes by points | "Counted by points" | `scheme: "points"` |
| An open item without points in a points course | "How many points is the final worth?" | The grade yes, "need" no (`cannot_say`) |
| A rule the app can't count | The quote, and "The number is without it" | Yes |

- **IMPLEMENT**, `read_cutoffs(quote)`: letter, then number, at least 3, letters and numbers both falling, none over 100. "A 93-100, A- 90-92" and "A 100-94" give the lower number. Anything else is null, and the common ones are used **and named as such**. Tried on 7 quotes: 4 read right, 3 left alone ("90-100 A").
- **IMPLEMENT**, `read_final_replaces(quote)`: only "final (exam) (will/can) replace(s) your/the lowest midterm/exam/test". With may, might, half, average, unless or petition: not read, and quoted. Read ones are used at once, labeled "as the app read it", with [Right] and [Not so], as in 07a.
- **IMPLEMENT**, extra credit: an item worth 0 points, one the student marked so, or a group with `is_extra_credit`.
- **VALIDATE**: each notice; each way to find a group; `expected` 10 with 6 items; a course with no scores, no weights, no items; the quotes of the trial.

#### 09a, Task 3: The grade (S9-02, S9-03, S9-05)
- **ACTION**: Build `fraction.rs`, `best_share.rs`, `calculate_grade.rs`, `show_percent.rs`.
- **MIRROR**: GRADE_INPUT, CALCULATE_GRADE
- **IMPLEMENT**, the rules, in this order:

| # | Rule |
|---|---|
| 1 | `excused` and `left_out` items are gone, above and below the line |
| 2 | An item with a score counts. A missing one without a score counts as 0 of its points, if `missing_is_zero`. All others are open and don't count yet. |
| 3 | An extra credit item adds to what was earned, not to what was possible. A score above the possible points simply counts. |
| 4 | A group's share is earned divided by possible, over all its counted items. So a 100-point quiz counts more than a 10-point one. |
| 5 | Dropped lowest: exactly the set whose removal leaves the **highest share**, never "the lowest percentage". Extra credit and never-drop items stay, and one item always stays. |
| 6 | Weighted: each group's share times its weight, divided by the sum of the weights **of the groups that have something counted**. A group with nothing graded yet doesn't lower or raise anything. |
| 7 | An extra credit group adds weight times share on top, and is not part of the sum |
| 8 | Points: all groups are one pot, and drops are chosen for the best total |
| 9 | "Final replaces lowest midterm": try each midterm with the final's share in place of its own, and without. The best total counts. No score on the final yet: no effect. |
| 10 | The letter is the first cutoff that the **unrounded** result reaches |

- **IMPLEMENT**, rule 5, `best_share`: start with the share of everything. For that share `q`, each item is worth `score - q x possible`; drop the lowest ones; take the new share; repeat until it no longer rises. With exact fractions it always ends, after at most 4 rounds in 5,000 trials, and always gave the same as trying every combination.
- **IMPLEMENT**, "based on 55% of the course": for each group weight times counted points divided by all points, open and still to come included. Dropped scores are not taken into account, and the words are "about" when the group drops any.
- **IMPLEMENT**, shown: one decimal, half up. If that would show a cutoff the result does not reach (86.96 as 87.0), two decimals, cut off, not rounded.
- **Why not decimals**: `0.1 + 0.2` is 0.30000000000000004. A student at exactly 87 could be told B. `crates/rules/src/grades` may not contain `f32`, `f64` or a decimal point in a number, and `architecture.rs` checks it.
- **GOTCHA**: how Canvas itself chooses dropped scores, treats weights that don't add up to 100, and adds extra credit groups is **unverified, confirm in 0A**. A different way there shows up as a difference in Task 5, not as a wrong number here.
- **VALIDATE**: the examples of Task 7, and the generated courses below them.

#### 09a, Task 4: What do I need, and what if (S9-10 to S9-13)
- **ACTION**: Build `what_is_needed.rs`, `WhatIf.tsx`, the target form.
- **MIRROR**: CALCULATE_GRADE
- **IMPLEMENT**, the formula. With nothing left to drop or replace:
```
need = (target - points of the final grade already earned) / weight of what is left
earned = sum over groups: weight x earned points / all points of the group       CHEM 101: 46.33
need for 87 = (87 - 46.33) / 0.45 = 90.38..., shown as 90.4
```
- **IMPLEMENT**, but with drops and replacing still open there is no single formula. So the code does not use one: `final_with(input, share)` gives **every open item the same share** and runs the whole calculation of Task 3. The result never falls when the share rises. `what_is_needed` therefore halves the range 0.0% to 100.0% in steps of 0.1 until it has the smallest share that reaches the target. That takes about 12 runs, under 10 ms.
- **IMPLEMENT**, the four answers:

| First that fits | Words |
|---|---|
| Nothing is open | "All scores are in." |
| 0% already reaches it | "Safe. Even with 0 on everything left you would have 46.3%." |
| 100% doesn't reach it | "Not possible any more. The best you can still reach is 91.3%, an A-." The highest target that is possible is one tap away. With open extra credit: "without extra credit". |
| Otherwise | "You need 90.4% on what is left:" and the open items with their weights |

- **IMPLEMENT**, splitting between items: the student fixes any of them, and "need" is worked out for the others. The page shows one such line by itself: the next open item with a date, at the average of its group so far, rounded to 5 ("If you get 85% on midterm 3, ..."). No line if only one item is open.
- **IMPLEMENT**, open extra credit counts as 0 here, since nobody should rely on it. A missing item counts as 0 too, and says "Handing it in would help" if that is still possible (09b).
- **IMPLEMENT**, what-if: `POST /api/grades/:course_id/what-if { scores }` puts the tried scores into a copy of the `GradeInput`, calls the same functions and answers with the result. **It writes nothing, not even to the log**, and has no way to: it gets the scores as a value and calls only pure functions after reading. The page asks 300 ms after the last key. Leaving the page clears it, and the box says "nothing here is saved". (The plan for the web app calculated in the browser and had no such route. Now the calculation exists only in Rust.)
- **IMPLEMENT**, target: a letter of the course's cutoffs or a percent, through `set_course_grading`, with undo. A letter moves with the cutoffs. A pass/fail course has "Pass", and asks once for the percent that passes.
- **GOTCHA**: "need" speaks about the average of points on what is left, not about each item. The words say "an average of".
- **VALIDATE**: examples 1, 2, 4, 6, 7; the tried scores equal to "need" give the target; the route leaves every table and the log unchanged; a search of the database after a what-if finds no tried number; an old answer that arrives late doesn't replace a newer one; "Can't reach your PC" on the phone.

#### 09a, Task 5: Why Canvas shows something else (S9-04)
- **ACTION**: Build `explain_difference.rs`.
- **IMPLEMENT**: at most 0.05 apart: "Canvas shows the same." Otherwise each reason below is **tried**: take our input, change this one thing to Canvas's way, calculate again. A reason that changes nothing is left out. One whose result is within 0.05 of Canvas's number explains it.

| # | Reason | What is changed | Words |
|---|---|---|---|
| 1 | `missing` | Missing items don't count | "it does not count your missing quiz 3" |
| 2 | `by_hand` | Only Canvas's scores, yours taken out | "you changed Quiz 2 here" |
| 3 | `left_out` | Items one side doesn't count | "it leaves out Lab 0" |
| 4 | `weights` | Canvas's group weights | "it has 40% for midterms, the syllabus 45%" |
| 5 | `no_weights` | By points only | "it does not use the weights" |
| 6 | `drops` | Canvas's number of dropped scores | "it does not drop the lowest quiz yet" |
| 7 | `replaces` | Without "final replaces midterm" | "it does not replace your lowest midterm" |

- **IMPLEMENT**: first each alone, in this order, then each pair. Never three: with enough changes, chance fits too (one or two reasons fitted a random number in 2.7% of 2,000 tries). So the words are "most likely because". Several that fit equally well are all named: "either ... or ...".
- **IMPLEMENT**, none fits: "**I don't know why.** The app and Canvas differ in: missing items, weights. A professor can also change a total by hand, or count a score you can't see. Ask them if it matters." No number is guessed.
- **IMPLEMENT**: Canvas shows no total: "Canvas shows no total for this course." The app's own number stands, with "Two scores are hidden" if some are.
- **VALIDATE**: CHEM 101 with 86.07 (missing), 84.17 (same), 88.4 (unknown, differs in `missing` and `no_weights`); each reason alone; a pair; two reasons that both fit.

#### 09a, Task 6: Screens, cutoffs, history (S9-05 to S9-07)
- **ACTION**: Build the routes and `src/web/grades/`.
- **MIRROR**: SERVICE_AND_ROUTE_PATTERN
- **IMPLEMENT**: `GET /api/grades`, `GET /api/grades/:course_id`, `PUT /api/grades/:course_id`. Scores use 02b's route for corrections. The list is sorted by name, never by grade, and no color says "bad".
- **GOTCHA**: a `Fraction` never leaves Rust. The routes send finished numbers as text ("90.4"), words, and Canvas's number. The page calculates nothing.
- **IMPLEMENT**, the working is a real table: group, weight, earned of possible, share, and what was dropped or replaced with the reason. Each line opens its items.
- **IMPLEMENT**, history: `grade_history(input)` works out the grade for each day a score came in, with today's rules and only the scores up to that day (`graded_at`, else the due date). Nothing is stored, so a corrected weight corrects the past too. A line chart drawn as SVG with the same numbers in a table under it, from 3 days on.
- **IMPLEMENT**, a course of kind `none`, or one that is no longer followed: not in the list. Its target and scores stay, and are back when it is followed again.
- **VALIDATE**: keyboard, phone width and axe as in 03b, Task 7; undo of each setting; pass/fail; no scores; two owners (01b's test).

#### 09a, Task 7: The worked examples and generated courses
- **ACTION**: Write `examples.rs`, `random_grades.rs` and their tests.
- All numbers below were computed with a throwaway version of these rules, and again by the formula beside them.

| # | Course | Result |
|---|---|---|
| 1 | **CHEM 101.** Midterms 45%: 80, 86 of 100, the third open. Quizzes 20%: 28, 27, missing (of 10), 28, 28, the others of 30. Homework 10%: 18, 17, 16, 18, 18 of 20, 5 more to come. Final 25%, open. | (45 x 0.83 + 20 x 111/130 + 10 x 0.87) / 75 = **84.2%, B**, based on 30 + 20 + 5 = 55%. For 87: **90.4%**. With 85 on midterm 3: **93.1%**. Canvas's way, quizzes 111/120: **86.1%**. For 93: not possible, at most 91.3%. |
| 2 | **Points only.** 45 of 50, 88 of 100, 18 of 20. Final of 130 open. | 151 / 170 = **88.8%**, B+. For 90: (270 - 151) / 130 = **91.6%** |
| 3 | **Drop the lowest, different points.** 80 of 100, 20 of 100, 1 of 20. | Dropping 20 of 100 leaves 81 / 120 = **67.5%**. Dropping the lowest percentage, 1 of 20, would leave 50%. |
| 4 | **Drops still open.** Quizzes 40%, 4 of 10 points, one dropped: 6 and 9 so far. Final 60%. | So far 9 / 10 = **90.0%**. For 85: 40 x (9 + 20x) / 30 + 60x = 85, so **84.3%** |
| 5 | **Extra credit.** Homework 50%: 38 and 42 of 40, and 2 points on an item of 0. Final 50%: 156 of 200. An extra group of 3%: 5 of 10. | 50 x 82/80 + 50 x 0.78 + 3 x 0.5 = **91.75%**, A-. Shown as 91.8%. |
| 6 | **Final replaces the lowest midterm.** Midterms 40%: 62, 84. Homework 20%: 90%. Final 40%. | So far 78.7%. For 80: **75.4%** on the final, without the rule 82.0%. With 80 on the final: **82.8%** instead of 79.2%. |
| 7 | **Weights add up to 95, one group empty.** Homework 30%: 27 of 30. Midterm 40%: 80%. Final 25% open. | (27 + 32) / 70 = **84.3%**, with the notice. For 85: (80.75 - 59) / 25 = **87.0%** |
| 8 | **Just under.** Two groups of 50%: 8.33 and 9.062 of 10. | 86.96. Shown as **86.96%, B**, not "87.0%, B" |
| 9 | **Excused or missing.** 9 of 10, nothing, 8 of 10. | Excused: **85.0%**. Missing: 17 / 30 = **56.7%** |

- **IMPLEMENT**, generated courses, 2,000 in `npm test`: 1 to 5 groups, drops, extra credit, missing, excused, points and weights. For each: the drops equal trying every combination; the final total never falls when the share rises; "need" is enough and 0.1 less is not; the same input in another order gives the same; adding an excused item changes nothing; tried scores equal to "need" reach the target. The trial of 5,000 found one mistake in the first version (a forced drop was skipped when only good scores may be dropped) and none after the fix.
- **VALIDATE**: 0 of 10, 10 of 10, 31 of 100, drop one: 50%. In a copy without the repeat of rule 5 it gives 37.3%, so the test can fail.

#### 09a, Task 8: Closing check, by the user
- **ACTION**: For **every** real course: work out the grade by hand from the syllabus and the scores in Canvas, before looking at the app. Then compare.
- **VALIDATE**: same to 0.1, or the working shows which rule differs. A wrong rule gets a made-up test first, then a fix. For each difference from Canvas, the app's reason is true, or it says it doesn't know. Only "matches" or "differs, because of rule 5" goes into `docs/results/09-results.md`: **no grades, no course names**, because the repo is public.

### Trace table
| Requirement | Task | Test |
|---|---|---|
| S9-01 scores from Canvas | 1 | Fake with fields present, absent, hidden |
| S9-02 grade from reviewed weights, with working | 2, 3, 6 | Examples 1, 7 |
| S9-03 groups, points, drops, extra credit | 2, 3 | Examples 2 to 5, generated courses |
| S9-04 both numbers and the likely reason | 5 | Each reason, pair, unknown |
| S9-05 own cutoffs, common ones named | 2, 3 | Quotes, example 8 |
| S9-06 enter or correct a score | 1, 6 | Sync stories, undo |
| S9-07 change over the semester (S) | 6 | History with a corrected weight |
| S9-10 what do I need | 4 | Examples 1, 2, 4, 6, 7 |
| S9-11 safe, or not possible | 4 | Example 1 with 45 and 93 |
| S9-12 what-if apart from real scores | 4 | No tried number anywhere |
| S9-13 target for each course | 4 | Letter, percent, pass, undo |
| Edge: hidden scores or totals | 1, 5 | Graded without a score, no total |
| Edge: weights unknown, or not 100 | 2 | Notices, example 7 |
| Edge: group with no grades yet | 3 | Example 7, rule 6 |
| Edge: final replaces lowest midterm | 2, 3 | Example 6, quotes |
| Edge: curves | 3, 6 | "Before any curve" is always there |
| Edge: pass/fail and ungraded | 1, 4, 6 | `kind`, items without points |
| Edge: dropped course | 6 | Unfollowed and followed again |
| Done when: matches a hand calculation | 7, 8 | Examples, by the user |
| Done when: differences explained | 5, 8 | CHEM 101, by the user |
| S9-20 to S9-24, other "Done when" | 09b | [Trace table there](#part-09b-grades-that-help) |

### Validation Commands
```bash
npm run check && npm test && npm run build && npm run test:e2e
```
New rules in `tests/architecture.rs`: only `crates/engine/src/grades/` names `course_grading` in SQL; only `crates/engine/src/knowledge/scores.rs` reads `submission.score`; `calculate_grade.rs` and what it imports have no floating-point arithmetic; `list_scores` and `grade_of` are not used by `crates/engine/src/ai`, `today`, `notify` or `study`.

### Acceptance Criteria
- [ ] Every trace row passes
- [ ] All nine examples and 2,000 generated courses pass
- [ ] Each real course was compared by the user

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| A weight or rule was read wrongly | Medium | High | Reviewed in 02c, quote beside it, the sum of weights checked, the working shown |
| Canvas names its fields differently | Medium | Low | All optional, marked for 0A |
| A reason for a difference fits by chance | Low | Medium | "Most likely", at most two reasons, both named if two fit |
| The professor drops or rounds in another way | Medium | Medium | The rule is written in the working. The user's hand check finds it. |

### Notes
- **For 09b**: `grade_of`, `final_with`, the column `no_extra_for`, and the `Change` area `grades`.
- **For Section 11**: scores and `course_grading` belong in "export" and "delete everything" (S1-36), and are the most private data the app has.
- **Confidence**: 8 out of 10. The calculation was tried. What Canvas really sends is open until 0A.

## Part 09b: Grades that help
### Summary
A course below its target gets a little more time: at most one extra block of 30 to 60 minutes for its next big item. It is placed **after** the whole plan is finished, only in time that is still free, so by construction it can't take anything from other work. The app also flags missing work that can still be handed in, compares what an hour is worth, says that a grade arrived without saying which, estimates the GPA, and answers grade questions in Chat. No grade leaves the PC in a message, and none reaches the AI.

### User Story
As a student, when a course is below what I want, my plan leans towards it a little, and I can see why and take it back.

### Problem -> Solution
A number alone changes nothing -> one extra block with its reason, one question while late work still counts, and one honest comparison.

### Metadata
- **Complexity**: Medium (about 16 small files)
- **Source PRD**: [docs/prd/09-grades.md](../prd/09-grades.md): S9-20 to S9-24, the last two "Done when" lines
- **Needs first**: [09a](#part-09a-knowing-where-you-stand), [04b](04-planner.plan.md#part-04b-living-with-the-plan), [05a](05-phone-and-briefs.plan.md#part-05a-messages), [07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), [08a](08-chat.plan.md#part-08a-chat-that-answers-and-does)
- **Part 9 proofs**: none are assigned to Section 9

### What Section 0 decides
| Result | What changes here |
|---|---|
| 0A: scores can't be read | No message about new grades. The student types scores, the rest works. |
| 0A: "missing" can't be read | Only a 0 without a hand-in, and what the student marks as missing |
| 0D: messages don't work | New grades are only shown in the app |

### UX Design
```
AFTER SETTING A TARGET                              GRADES
 Target for Stats: A-                    [Undo]      THIS WEEK, AN HOUR ON
 1 block was added:                                    Chem midterm 3        up to 15 points, 6 h left   2.5 an hour
 Tue Oct 6, 1:10 - 2:10 pm                             History discussion 5  up to 1 point,  2 h left    0.5 an hour
 Stats midterm, extra time                            An hour on Chem is worth more than an hour on History.
 "Stats is at 88.8%, below your A- (90%)."
 [Move] [No extra time for this]                     GPA ESTIMATE  3.30  from 3 courses, 10 credits
                                                      From today's letters. Common scale.  [Change]
NEEDS YOU
 Chem problem set 4 is marked missing. It can still   PHONE
 be handed in until Fri Oct 9, 11:59 pm.               A grade arrived in Bio. Tap to see it.
 "Late work loses 10% per day, up to 3 days."  p. 3
 [Plan it]  [I handed it in]  [Leave it]
```
| Touchpoint | Behavior |
|---|---|
| Block on Today, in the brief, on the study screen | "Stats midterm, extra time". Reason: "Extra time you set up in Grades". No number, no "below". |
| Grades page | The full reason, with numbers |
| No room this week | "There is no free time for extra Stats work this week." Nothing else changes, and nothing asks. |

### Mandatory Reading
[Part 09a](#part-09a-knowing-where-you-stand), all of it. [Part 04a](04-planner.plan.md#part-04a-making-the-plan): MAKE_PLAN, Tasks 3 to 6. [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan): REPLAN_PATTERN, Tasks 1, 2. [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up): WISHED_PLAN, `work_store.rs`. [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages): MESSAGE_KIND, Tasks 5, 6. [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does): CHAT_REGISTRY, CHAT_ANSWER, Task 8.

### External Documentation
No external research needed. Everything here is our own rules on our own data.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: MIGRATION_PATTERN, ACTIVITY_PATTERN, TEST_STRUCTURE (01a), QUESTION_CONTRACT (02b), MAKE_PLAN (04a), REPLAN_PATTERN (04b), MESSAGE_KIND (05a), WISHED_PLAN (07b), CHAT_REGISTRY (08a), CALCULATE_GRADE (09a). This plan adds one, also **planned, not yet real code**.

#### EXTRA_TIME
```rust
// crates/rules/src/planner/plan_with_extra.rs - pure. A second pass after plan_with_wishes (07b), which stays as it is.
// PlanInput (04a) gets extras: Vec<WorkItem>, with keys "extra:<task_id>". Empty: the result is the same as without.
pub fn plan_with_extra(input: &PlanInput) -> PlanOutput;         // how the planner is always called from now on
// crates/engine/src/grades/extra_time.rs - the only code that decides who gets extra time
pub fn collect_extras(db: &OwnerDb, work: &[WorkItem], now: Timestamp) -> Result<Vec<WorkItem>>;
// crates/rules/src/grades/at_stake.rs - pure
pub fn points_at_stake(input: &GradeInput, task_id: &Id) -> Option<Fraction>;   // of the final grade, in percent points
// WorkItem (04a) gets one more field: is_at_risk: bool, normally false. The last tie-breaker before `key`.
```

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/migrations/0016-grades-in-use.sql` | CREATE | `seen_task.has_score` |
| `crates/rules/src/planner/`: `plan_with_extra.rs`; `plan_types.rs`, `place_work.rs`, `describe_block.rs`, `find_choices.rs`, `pull_forward.rs` | CREATE; UPDATE | EXTRA_TIME and its callers, the tie-breaker, its words |
| `crates/engine/src/planner/`: `save_plan.rs`, `collect_work.rs`, `replan.rs`, `day_actions.rs`, `work_store.rs` | UPDATE | Call it, late work, the hash, keys `extra:` |
| `crates/rules/src/grades/`: `at_stake.rs`, `late_rule.rs`, `gpa.rs` | CREATE | Pure rules |
| `crates/engine/src/grades/`: `extra_time.rs`, `missing_work.rs`, `grade_messages.rs`; `crates/engine/src/notify/task_changes.rs` | CREATE; UPDATE | Behavior, `has_score` |
| `crates/rules/src/knowledge/field_schemas.rs`, `crates/engine/src/knowledge/tasks.rs` | UPDATE | Field `late_until` |
| `crates/engine/src/chat/questions/grade.rs`; `courses.rs`, `crates/engine/src/core/settings.rs`, `crates/engine/src/app.rs` | CREATE; UPDATE | The answer in Chat, `grade_push`, wiring |
| `src/web/grades/`: `ExtraTime.tsx`, `Payoff.tsx`, `GpaEstimate.tsx` | CREATE | Screens |
| `tests/fixtures/chat/requests.rs`, `tests/support/chat_world.rs`, `tests/rules/planner/plan_properties.rs`, `tests/e2e/section-9.spec.ts` | UPDATE, CREATE | Proofs |

### NOT Building
- Raising the `weight` of items in a weak course. 04a's note suggested it. But weight decides who goes short in an overfull week, so it could push out exam study of another course.
- Extra time that others must make room for, extra time today, or a second extra block for one item.
- Predicting how much a grade rises per hour. "At stake" is what an item can give or cost, not a forecast.
- Setting targets or typing scores in Chat. S8-10's list doesn't ask for it. Chat links to the page.
- A semester or multi-year GPA from old courses.

### Step-by-Step Tasks

#### 09b, Task 1: The second pass (S9-20)
- **ACTION**: Build `plan_with_extra.rs` and the tie-breaker.
- **MIRROR**: EXTRA_TIME, WISHED_PLAN
- **IMPLEMENT**:
```
own  = extra blocks that are pinned or have started: the student's, treated like every other block
main = plan_with_wishes(input without extras and their blocks, but with an item for each `own` block:
       its key, need = the minutes of its own blocks)                                the plan as if grades did not exist
for each extra, in the given order, that has no own block:
    free  = the day's free time minus every block of the plan so far, with 10 minutes on both sides
    limit = three quarters of the day's limit, minus what is studied and planned that day
    place it with make_plan, alone, its old block kept if it still fits
    not all of it fits -> no block at all
blocks = main + extras;   short, pinned_problems = main's, untouched
```
- **IMPLEMENT**, `own`: 04a's step 1 removes every block whose item isn't in `work`, pinned or not, so its item has to be there. If the course no longer wants an extra for it, the block goes, like any block whose work is done.
- **Why this and not a heavier weight**: `main` sees no extra the student hasn't started or pinned. So an extra can't move, shorten or push out anything, whatever its deadline. An extra block even gives way within the last 3 hours, unless it has started or the student pinned it.
- **IMPLEMENT**, the tie-breaker, the "fifth" of prd/04: in 04a's order of items, `is_at_risk` stands after "started" and before `key`. It is true for the items of a course below its target, and decides only between items with the same deadline, weight and start. Existing blocks stay where they are.
- **IMPLEMENT**: `make_and_save_plan`, `find_choices` and `pull_forward` call `plan_with_extra` instead of `plan_with_wishes`. Extras are part of `input_hash` (04b, Task 1). `short` never names an extra, so `does_not_fit` never asks about one.
- **IMPLEMENT**, saved blocks: `work_key` `extra:<task_id>`, `course_id`, **no `task_id`**, reason `target`. With a `task_id` its minutes would count as time spent on the item, and the normal plan would get shorter by the same amount. Its words and links (`describe_block.rs`, `links_for_block`) are those of the task named in the key.
- **Worked example**, 04a's example 1 with Stats below its target. The midterm needs 360, a quarter is 90, so 60. Range: Mon Oct 5 to Sun Oct 11.

| Day | Planned | Three quarters of the limit | Room for 60? |
|---|---|---|---|
| Mon | 120 | 135 | no |
| Tue | 45 | 135 | yes, the smallest part planned (a third), and the earliest |
| Wed, Thu | 135 | 135 | no |
| Fri | 75 | 135 | yes |
| Sat, Sun | 75, 60 | 180 | yes |

  Result: **Tue Oct 6, 1:10 to 2:10 pm**, after the reading. The other ten blocks are the same to the minute.
- **IMPLEMENT**, 04a's 13 rules, checked again. `plan_properties.rs` gets extras for 1 to 3 items and a random `is_at_risk`, and these rules:

| # | Rule | From |
|---|---|---|
| 1 to 8 | Hold for the extra blocks too, with two exceptions: an extra that finds no place is dropped and not "short" (5), and one within the next 3 hours may give way (8) | 04a |
| 9, 10 | Hold for all blocks but the extra ones, which may move or go | 04a |
| 11, 12 | Hold with an extra counted as the lightest item | 04a |
| 14 | Without the extra blocks, the plan and what is short are **identical** to the plan without extras. With an `own` block: identical to the plan with that time taken. | S9-20 |
| 15 | No extra block today, none on a day over three quarters of its limit | "gentle" |
| 16 | Taking the target away gives exactly the plan without extras | Done: undo |

- **Tried** with the throwaway planner of 04a and 07b, on 5,000 generated weeks with 6,067 wished extras: rules 1 to 5, 7, 12 and 14 to 16 were never broken, also after one deadline moved (3,302 weeks). 2,829 extras found a place, 1,455 of 1,566 stayed where they were after the change. With a random `is_at_risk`, the failures of the trial planner were the same two weeks as without it (step 8 of 04a, which the trial leaves out in that test).
- **GOTCHA**: an extra may stand 10 minutes after heavy work, because the 60-minute spacing only looks at the item itself.
- **VALIDATE**: the example; the rules on 2,000 weeks; let the extra enter `main` in a copy and see rule 14 fail; the times still hold (200 ms without wishes, 500 ms with them).

#### 09b, Task 2: Who gets extra time (S9-20)
- **ACTION**: Build `at_stake.rs`, `extra_time.rs`, `ExtraTime.tsx`, the setting `grade_push` (`on`, `off`).
- **IMPLEMENT**, a course counts as below its target when all hold: followed, graded, a target is set, something has a score, `grade_of` has a result below the target, and `what_is_needed` says `need`. Not possible any more: no push, and the page offers the next target. Weights unknown: only if the course goes by points.
- **IMPLEMENT**, `points_at_stake`: the final total with full points on this item, minus the total with 0 on it, both by `final_with`, everything else at the share so far. So a quiz that would be dropped anyway has little at stake, by itself. CHEM 101: midterm 3 has 15, the final 25.
- **IMPLEMENT**, one item for each such course: it is in `work` (so it is open, dated and planned), its `target` is after tomorrow and within 14 days, and it isn't in `no_extra_for`. An item that already has an extra block stays chosen. Otherwise the most at stake, then the earlier deadline, then `key`. At most 3 courses, by points at stake per hour (Task 4).
- **IMPLEMENT**, the work item:

| Field | Value |
|---|---|
| `key`, `weight`, `spread`, `is_heavy` | `extra:<task_id>`, 0, `any`, false |
| `need` | A quarter of the item's estimate, rounded to 5, at least 30, at most 60, minus extra time already spent |
| `earliest` | Start of tomorrow, or when the item opens |
| `calm_from` | 7 days before `target` |
| `target`, `deadline` | Both the item's `target` (04a): the evening before an exam, 24 hours before a hand-in |

- **IMPLEMENT**, answers, one more case in `work_store.rs`: done closes it. "Didn't do it" plans it again. "More time" closes it and adds the minutes to the item's own estimate. [No extra time for this] writes `no_extra_for`, with undo.
- **IMPLEMENT**, seeing and undoing: after a target is set, the page shows what the plan did (`PlanChange`), or that there was no room. [Undo] takes the target back, and the block with it. The change area `grades` asks for a plan like any other, so a new score does it too.
- **GOTCHA**: `purpose` and `reason_text` are in `/api/today`, in messages and in the phone's copy. So they never hold a percentage, a letter, a target, or "below".
- **VALIDATE**: each condition alone; a target that a new score reaches (block gone); two courses; the item handed in; switch off; undo; "more time".

#### 09b, Task 3: Missing, but not lost (S9-21)
- **ACTION**: Build `late_rule.rs` (pure), `missing_work.rs`, the field `late_until`.
- **MIRROR**: QUESTION_CONTRACT
- **IMPLEMENT**, flagged: Canvas or the student says missing, or the score is 0 and nothing was handed in. Not excused, not hidden, not marked handed in. A 0 **with** a hand-in asks nothing, and the working says "0, though something was handed in. Worth asking."
- **IMPLEMENT**, `read_late_rule(quote)` on the course's `late_work` policy:

| Words | Result |
|---|---|
| "no late work", "late homework will not be accepted" | none |
| "up to 3 days", "within 48 hours", "up to one week late" | until: due date plus that |
| "10% per day", no other limit | until: the day it reaches 0, here 10 days |
| unless, except, discretion, permission; more than one kind of work; two limits; "after one week"; "5 points per day"; "three late days" | unknown |

  Tried on 14 quotes: 7 read, 7 left as unknown, none read wrongly.
- **IMPLEMENT**, until when, the first that fits:

| Situation | Then |
|---|---|
| Canvas's `closes_at` is over | No question. The working says "Closed". |
| An exam, or a quiz without a `closes_at` still to come | No question here. A missed exam is 07b's `missed_exam`. |
| Rule `none` | No question. The working shows the quote. |
| Rule `until` | The earlier of that and `closes_at`. Over: no question. |
| Rule unknown, due at most 14 days ago | Ask, with the quote or "The late policy is not known", and "Ask your professor whether it still counts." |

- **IMPLEMENT**: the question `missing_work:<task_id>`, `is_private: true`, `relevant_on` and `expires_on` are the last day. [Plan it] writes `late_until` (unknown: with a date to pick), so `collect_work` plans the item with that deadline, although its due date is over. [I handed it in] writes `hand_in`. [Leave it] ends it. A score or hand-in in Canvas withdraws it.
- **GOTCHA**: `late_until` never changes `due`. The item still says "was due Tue Oct 6".
- **GOTCHA**: the words are "can still be handed in, by the syllabus". Never how many points it will bring.
- **VALIDATE**: each row; the 14 quotes; a weekend; a rule of 3 days with Canvas closing after 1; handed in on day 2; undo of [Plan it] (the block goes).

#### 09b, Task 4: What an hour is worth, and the GPA (S9-22, S9-24)
- **ACTION**: Build `Payoff.tsx`, `gpa.rs`, `GpaEstimate.tsx`.
- **IMPLEMENT**: for open items due in the next 7 days, or with a block in them: `points_at_stake` divided by the hours still to plan (`need`, 04a). The best item of each course, highest first. The sentence "An hour on Chem is worth more than an hour on History" appears only if the first has at least 1.5 times as much. Otherwise: "About the same."
- **IMPLEMENT**, under it, always: "Points an item can give or cost, for each hour the app expects. Not a forecast."
- **IMPLEMENT**, `estimate_gpa(courses)`: credits times grade points, divided by the credits, in fractions, two decimals. A and A+ 4.0, A- 3.7, B+ 3.3, B 3.0, B- 2.7, C+ 2.3, C 2.0, C- 1.7, D+ 1.3, D 1.0, D- 0.7, F 0, "common scale", and each value can be changed (setting `grade_points`). Pass/fail courses, and those without a letter or credits, are left out **and named**.
- **Example**: Chem 4 credits B, Stats 3 credits B+, History 3 credits A-: (12 + 9.9 + 11.1) / 10 = **3.30**.
- **VALIDATE**: the example; no credits; one course; an item without an estimate (not compared); a droppable quiz.

#### 09b, Task 5: "A grade arrived" (S9-23)
- **ACTION**: Write migration `0016`, extend `task_changes.rs`, build `grade_messages.rs`.
- **MIRROR**: MESSAGE_KIND
- **IMPLEMENT**: `seen_task` gets `has_score`, yes, no or null, **never the score**. Null means not looked at yet: all rows are null after the migration, and the first look fills them in and tells nothing. Otherwise every old score would be "new" on the day of the update. When a Canvas score appears for a task already seen, `task_change` gets the field `score` with no value. The kind `changed` (05a) skips that field. A task seen for the first time writes none, so connecting Canvas in week 8 sends nothing.
- **IMPLEMENT**, kind `new_grade`: rank 65, 12 words, combines, not urgent. `item` `new_grade:<task_id>`, so it is told once, also if the score is corrected later. `send_at` 10 minutes after it was seen, valid for 24 hours, `line` null.

| Case | Text |
|---|---|
| One course | "A grade arrived in Bio. Tap to see it." |
| Several | "Grades arrived in Bio and Chem. Tap to see them." |
| `hide_names` | "A grade arrived. Tap to see it." |

- **IMPLEMENT**: the link is `/grades/<course_id>`. The item's title is not in the text, since "Midterm 2" and a buzzing phone say enough. A score typed by the student tells nothing.
- **GOTCHA**: `collect` gets course ids and names only. `grade_messages.rs` may not use `scores.rs` or `course_grades.rs`, and `architecture.rs` checks it.
- **VALIDATE**: 05a's "nothing private" test with marked scores, letters and targets, over **all** kinds, extra blocks included; 12 grades in one sync (one message); first sync; the first run after migration `0016` with old scores (nothing); joined tasks; a corrected score.

#### 09b, Task 6: Grades in Chat (S8's `grade`)
- **ACTION**: Build `questions/grade.rs` and register it under the same name.
- **MIRROR**: CHAT_REGISTRY, CHAT_ANSWER
- **IMPLEMENT**: lines of kind `own`, from "your Grades page": the grade, its letter, what it is based on, the target and what is needed, and Canvas's number with the reason. A target or score in the message (`amount`, `to`) is used for this one answer and **not stored**. Links: [See the working] [What if].
- **IMPLEMENT**, new `plain` patterns: "what's my grade in {course}", "how many points do i need", "what do i need on the {item}", "what do i need in {course}". The set changes: `chat_world.rs` gets example 1 of 09a as Chem's scores, with midterm 3 on Nov 12 and the final on Dec 15, so no other row changes. These patterns were not tried yet, unlike those of 08a.

| # | Request | By | Expected |
|---|---|---|---|
| 19 | how many points do I need | P | Only Chem has scores here, so the answer of row 62, for the course. With two or more: "In which course?" |
| 61 | what's my grade in chem | P | 84.2%, B, based on 55%, before any curve. Canvas's 86.1% and why. |
| 62 | what do i need on the chem final | P | No target set: "For which grade?" [A-] [B+] [B]. With B+: 90.4% on all that is left, the final among it. |
| 63 | what do i need in chem for an A | AI | "Not possible any more", at most 91.3%, an A- is |
| 64 | what if i get 85 on chem midterm 3 | AI | 84.6% so far. With target B+: 93.1% on the rest. Nothing is stored. |

- **GOTCHA**: an answer with a grade is kept in the chat history on the PC, like every answer. It never goes to the model, because only typed messages are passed on (08a, Task 2). `explain` (08b) gets no grade either.
- **VALIDATE**: the rows; AI off; the marker test of 08a, Task 2, with marked scores in every table, run over **every** AI job of the app (reading, chat, explain).

#### 09b, Task 7: Closing checks
- **ACTION**: Write `section-9.spec.ts` with the made-up week, and the steps for the user.
- **IMPLEMENT**, the story: open Chem, see 84.2% and why Canvas shows 86.1%; try 85 on midterm 3, reload, it is gone; set Stats to A-, one block is added on Tuesday, Today shows it without a number; undo, the plan is as before; a missing problem set, [Plan it]; a new score arrives, the fake phone gets the text without it.
- **IMPLEMENT**: search everything the fake phone received, `/api/today`, the phone's kept copy, the logs and every AI prompt of the run for the marked scores. None is found.
- **VALIDATE** by the user, noted in `docs/results/09-results.md` without grades or course names:
  1. 09a, Task 8, for every real course.
  2. Set a target above the current grade: is there one extra block, does it say why, and does undo take it away?
  3. The next real grade: the phone says that it arrived, and not what it is.

### Trace table
| Requirement | Task | Test |
|---|---|---|
| S9-20 gentle push, reason shown | 1, 2 | Rules 14 to 16, worked example |
| S9-21 zero or missing while late work counts | 3 | Each row, 14 quotes |
| S9-22 compare the payoff (S) | 4 | 1.5 times, "about the same" |
| S9-23 new grade message without the grade (S) | 5 | "Nothing private", first sync |
| S9-24 GPA estimate with credits (S) | 4 | 3.30 |
| Edge: dropped course | 2 | Unfollowed: no push, no question |
| Edge: weights unknown | 2 | No push |
| Done when: a target changes the plan, seen and undone | 1, 2, 7 | Rule 16, whole-app test, by the user |
| Done when: no grade in any notification | 5, 7 | Marked scores in all kinds |
| All others | 09a | [Trace table there](#part-09a-knowing-where-you-stand) |

### Validation Commands
```bash
npm run check && npm test && npm run build && npm run test:e2e
PLAN_WEEKS=20000 cargo test --release -p tests --test rules planner   # once, because the planner changed
```
New rules in `tests/architecture.rs`: no file outside `crates/rules/src/planner` calls `make_plan` or `plan_with_wishes`; `crates/engine/src/notify` and `crates/engine/src/ai` use nothing from `crates/engine/src/grades` or `scores.rs`, except `has_score` in `task_changes.rs`, which answers only yes or no.

### Acceptance Criteria
- [ ] Every trace row passes
- [ ] The four "Done when" lines in the PRD are ticked, three of them also by the user
- [ ] The Section 9 row in `docs/PRD.md` part 6 is updated

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| The push does nothing in a full week, and seems broken | High | Low | The page says that there was no room |
| A late rule is read too generously | Low | High | Doubt means "ask", the quote is always there, `closes_at` wins |
| A grade slips into a message later | Low | High | Scores are outside `TaskView`, import rules, marked scores in one test over all kinds |

### Notes
- **For Section 10**: call `plan_with_extra`, never `plan_with_wishes` or `make_plan`. Reviews lower the day's `limit` (10a, Task 6), so the "three quarters" of Task 1 count from what is left. Practice results are not scores: they never go into `list_scores`.
- **For Section 11**: with several students, `course_grading` and `seen_task` have the owner column like all tables.
- **Confidence**: 8 out of 10. The second pass was tried. How Canvas reports "missing" is open until 0A.
