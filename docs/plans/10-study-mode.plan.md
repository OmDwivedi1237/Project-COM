# Implementation plan: Section 10, Study mode

The one plan for this section. It has 3 parts, built in this order. Finish one part, run its checks and commit before starting the next.

| Part | What works after it |
|---|---|
| [10a Focus sessions, notes, cards and reviews](#part-10a-focus-sessions-notes-cards-and-reviews) | A timer beside the slides, notes, and flashcards that come back |
| [10b Exam plans](#part-10b-exam-plans) | Each exam block says which topics to study, weakest first |
| [10c Study help from the AI](#part-10c-study-help-from-the-ai) | Summaries and practice questions, but only after you judged them good enough |

Inside a part, "this plan" means that part, and "Task 3" means that part's Task 3. A task in another part is written with its label, such as "10a, Task 3".

## Needs the user

### For part 10a
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | Time for reviews | 10 minutes of each day's limit, as soon as there is a first card. 0 to 20, in Settings. 0 switches reviews off. |
| 2 | When cards come back | Missed: in 3 days. Known: after 7, 14, 30, then every 60 days |
| 3 | A work and break rhythm | Off. 25 and 5, or 50 and 10, can be chosen on the study screen |
| 4 | Today's cards on the phone while the PC is off | Yes, to read only. Answers can't be saved then. |
| 5 | **Try one real block** from tap to studying with a watch, and use the cards for two weeks (Task 7) | Section 10 stays open until it is done |

### For part 10b
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | What an exam covers, when nothing says it | Everything since the last exam of the course, and one question that can be answered with one tap |
| 2 | How much more time a weak topic gets | Weak 3 parts, not rated or okay 2, strong 1. A lecture never caught up counts like weak. |
| 3 | Time for an exam | As in Section 4: 6 hours, 10 for a final, over the 5 (10) days before. Changing the topics doesn't change it. |
| 4 | **Rate the topics of one real exam** and look at the plan (Task 6) | Section 10 stays open until it is done |

### For part 10c
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | **Judge 50 questions, and the terms, summaries and explanations with them** (Task 5), about an hour | Everything in this plan stays off. 10a and 10b work without it. |
| 2 | Do your professors allow AI study tools? (PRD, part 14) | On. If the course's documents mention AI, that course is off until you have read the sentence and answered. |
| 3 | Which lectures get this by themselves | Classes of the last 14 days, and those of an exam in the next 14. All others on a tap. |
| 4 | What an open online quiz means | The app asks "Are you taking it now?" before any AI help in that course. It can't know by itself. |

## Part 10a: Focus sessions, notes, cards and reviews
### Summary
One tap on [Start] shows the slides, the goal and a timer on one screen. The student can pause, extend or stop early, and write a note that belongs to the lecture. Cards written by hand come back after 3, 7, 14, 30 and 60 days, about 10 minutes a day, and those minutes are part of the daily limit. Nothing in this plan uses AI. 10b (exam plans) and 10c (everything with AI) build on it.

### User Story
As a student, I tap Start and everything is open, and what I studied comes back before I forget it.

### Problem -> Solution
The study screen of 05b has links and a clock, and nothing checks what stayed -> the material sits next to the timer, and a card box of ten minutes a day.

### Metadata
- **Complexity**: Large (about 25 small files)
- **Source PRD**: [docs/prd/10-study-mode.md](../prd/10-study-mode.md): S10-01 to S10-05, S10-21 (cards by hand), S10-22, S10-23, S10-26, S10-41 for cards, two edge cases, the first and last "Done when" lines
- **Needs first**: [04b](04-planner.plan.md#part-04b-living-with-the-plan), [05b](05-phone-and-briefs.plan.md#part-05b-the-app-on-the-phone), [06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), [09b](09-grades.plan.md#part-09b-grades-that-help) (only because it is the last to change the planner)
- **Order**: 10a, then [10b](#part-10b-exam-plans), then [10c](#part-10c-study-help-from-the-ai). 10a and 10b ship even if the local AI never passes 10c's gate.
- **Part 9 proofs**: none are assigned to Section 10

### What Section 0 decides
| Result | What changes here |
|---|---|
| 0B under 4: lectures can't be matched | Notes and cards belong to a class day the student picks. Everything else stays. |
| 0D: the phone can't reach the PC | Everything works on the PC only |
| 0C (AI) | Nothing. This plan has no AI. |

### UX Design
```
STUDY                                             REVIEW   4 of 12
 Bio midterm 2: membranes, transport               Bio, lecture 9
 Goal: go through slides 1 to 31                   What does the sodium-potassium pump move,
 Sat Oct 17, 12:00 - 1:15 pm                       and in which direction?
 [ 24 min ]  until 1:15    [Pause] [+10] [Finish]              [Show the answer]
+--------------------------------+                ---------------------------------------
| slide 14 of 31      [<] [>]    |                 3 Na+ out, 2 K+ in, for each ATP
|  (the slide, drawn by 06a)     |                 [Slide 14]           [Missed it] [Knew it]
+--------------------------------+                                                    [Undo]
 [Open in Canvas]
 NOTES, lecture 9                                 TODAY
 [ the pump needs ATP...        ] Saved            Review: 12 cards, about 6 min   [Start]
 [Make a card]
```
| Touchpoint | Behavior |
|---|---|
| [Start] | Starts the timer. The material is already on the screen, so there is no second tap. |
| [Finish] | "How did it go?" of 04b, with the studied minutes filled in. Stopping early gets the same words as finishing. |
| Phone | Goal and timer on top, then Slides and Notes, one at a time |
| Reviews over the limit | "The others wait. Nothing to catch up on." No number, no red. |

### Mandatory Reading
[Part 05b](05-phone-and-briefs.plan.md#part-05b-the-app-on-the-phone): STUDY_VIEW, OFFLINE_COPY, Tasks 2 to 4. [Part 04a](04-planner.plan.md#part-04a-making-the-plan): STUDY_BLOCK, Tasks 5, 7. [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan): BLOCK_ACTIONS, Tasks 3, 4, 7. [Part 06a](06-materials-and-lectures.plan.md#part-06a-the-library): LIBRARY_CONTRACT, Task 5. [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides): LECTURE_VIEW, Task 7. [Part 01a](01-canvas-connection.plan.md#part-01a-foundation): MIGRATION_PATTERN, ACTIVITY_PATTERN.

### External Documentation
Checked 2026-12-26.

| Topic | Source | Key takeaway |
|---|---|---|
| Card boxes | [K-State, Leitner system](https://www.k-state.edu/aac/success-tools/collection/leitner_system.html) | Known cards move to a box that is seen less often, missed ones move back. Sources differ on the exact days, so ours are our own choice. |
| Why spacing and quizzing | [IES practice guide 2007-2004](https://ies.ed.gov/ncee/WWC/Docs/PracticeGuide/20072004.pdf) | Spacing learning over time and using quizzes are two of its recommendations. **Unverified**: only its summary was seen, not the full text. |
| Longer memory needs longer gaps | [Cepeda and others, 2008](https://escholarship.org/uc/item/0kp5q19x) | The best gap grows with the time until the test. **Unverified**: read in search results only. |
| SM-2 | [SuperMemo](https://super-memory.org/english/ol/sm2.htm) | 1 day, 6 days, then times a factor from a grade of 0 to 5. The page states no permission for use. |
| FSRS | [open-spaced-repetition](https://github.com/open-spaced-repetition) | MIT, versions in several languages. Tuned weights, target retention, optional chance. |
| Cards into Anki | [Text files](https://docs.ankiweb.net/importing/text-files.html) | UTF-8, header lines such as `#separator:tab` and `#html:false`. Fields with a tab, line break or quote stand in double quotes. Other lines starting with `#` are comments. |

**Chosen: fixed gaps, as in a card box, in 10 lines of our own.** SM-2 needs six grades instead of two buttons, and gives no permission in writing. FSRS is better for thousands of cards over years, but nobody can check its dates by hand, and it is one more dependency. If the student later wants it, `study_review` holds every answer it needs. No new library.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: MIGRATION_PATTERN, REPOSITORY_PATTERN, ACTIVITY_PATTERN, TEST_STRUCTURE (01a), BLOCK_ACTIONS, REPLAN_PATTERN (04b), STUDY_VIEW, OFFLINE_COPY (05b), LIBRARY_CONTRACT (06a), LECTURE_VIEW (06b). This plan adds two, also **planned, not yet real code**.

#### STUDY_ITEM
```sql
CREATE TABLE study_item (
  owner_id TEXT NOT NULL REFERENCES owner(id), id TEXT NOT NULL,
  course_id TEXT NOT NULL, meeting_id TEXT, material_id TEXT, page INTEGER,   -- the slide it comes from, if any
  kind TEXT NOT NULL,                 -- card. 10c adds term and question.
  made_by TEXT NOT NULL,              -- you | ai. An AI item stays "ai" after an edit, with edited_at.
  front TEXT NOT NULL, back TEXT NOT NULL,
  state TEXT NOT NULL,                -- active | removed. 10c adds wrong and retired.
  gap_days INTEGER NOT NULL,          -- 3 | 7 | 14 | 30 | 60
  last_on TEXT, next_on TEXT,         -- days at school. next_on null: not in the reviews.
  was_missed INTEGER NOT NULL,
  created_at TEXT NOT NULL, edited_at TEXT,
  PRIMARY KEY (owner_id, id),
  FOREIGN KEY (owner_id, course_id) REFERENCES course(owner_id, id)
) STRICT;
CREATE TABLE study_review (           -- one row for each answer, never changed. [Undo] deletes the last one.
  owner_id TEXT NOT NULL REFERENCES owner(id), id TEXT NOT NULL,    -- id: made by the page, so a repeat is the same answer
  item_id TEXT NOT NULL, answered_on TEXT NOT NULL, is_right INTEGER NOT NULL,
  before TEXT NOT NULL,               -- JSON: gap_days, last_on, next_on, was_missed, for undo
  created_at TEXT NOT NULL,
  PRIMARY KEY (owner_id, id), FOREIGN KEY (owner_id, item_id) REFERENCES study_item(owner_id, id)
) STRICT;
```
```rust
// crates/engine/src/study/study_items.rs - the only code that touches both tables
pub struct StudyItem { pub id: Id, pub kind: StudyKind, pub course_id: Id, pub meeting_id: Option<Id>,   // Card | Term | Question
    pub source: Option<SlideSource>,                                       // { label: "Slide 14, lecture 9", app_path, web_url }
    pub made_by: MadeBy, pub front: String, pub back: String, pub next_on: Option<Date> }                 // You | Ai
pub fn list_items(db: &OwnerDb, filter: &ItemFilter) -> Result<Vec<StudyItem>>;                           // { course_id, meeting_ids, ids }
pub fn add_card(db: &OwnerDb, input: NewCard, now: Timestamp) -> Result<Id>;                              // edit, remove, put back: with undo
pub fn answer_item(db: &OwnerDb, review_id: &Id, item_id: &Id, is_right: bool, now: Timestamp) -> Result<()>;
pub fn undo_answer(db: &OwnerDb, review_id: &Id) -> Result<()>;                                           // only the item's last one
```

#### REVIEW_SCHEDULE
```rust
// crates/rules/src/study/review_schedule.rs - pure. Days are plain dates at school. No clock, no chance.
pub const REVIEW_GAPS_DAYS: [u32; 5] = [3, 7, 14, 30, 60];
pub struct ReviewState { pub gap_days: u32, pub last_on: Option<Date>, pub next_on: Option<Date>, pub was_missed: bool }
pub fn after_answer(state: &ReviewState, is_right: bool, today: Date) -> ReviewState;
pub fn pick_reviews(items: &[ReviewItem], today: Date, exams: &[ExamItems], max: usize) -> Vec<Id>;
    // ReviewItem { id, state }. ExamItems { on, item_ids }: from 10b, empty until then
```

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/migrations/0017-study.sql` | CREATE | `study_item`, `study_review`, `study_note`; `study_block.paused_at`, `paused_seconds` |
| `crates/rules/src/study/`: `review_schedule.rs`, `study_timer.rs`, `plain_notation.rs`, `card_file.rs`; `study_view.rs`, `suggest_minutes.rs` | CREATE; UPDATE | Pure rules |
| `crates/engine/src/study/`: `study_items.rs`, `reviews.rs`, `notes.rs`; `study_view.rs`, `routes.rs` | CREATE; UPDATE | Behavior |
| `crates/engine/src/planner/`: `block_actions.rs`, `build_input.rs`, `day_actions.rs`, `planner_questions.rs`, `suggest_moves.rs`; `crates/rules/src/planner/find_choices.rs` | UPDATE | Pause, extend; the minutes kept for reviews, and added again where a limit is shown or written (Task 6) |
| `crates/engine/src/materials/lectures.rs`, `crates/engine/src/calendar/today.rs`, `crates/engine/src/core/settings.rs` | UPDATE | Notes on a lecture; the review line; `review_minutes`, `study_rhythm` |
| `src/web/study/`: `StudyMaterial.tsx`, `NoteBox.tsx`, `ReviewPage.tsx`, `CardForm.tsx`, `CardList.tsx`; `StudyPage.tsx`, `StudyTimer.tsx`; `src/web/core/offline-rule.ts`, `src/web/service-worker.ts` | CREATE; UPDATE | Screens |
| `tests/rules/study/`, `tests/engine/study/`, `tests/e2e/section-10a.spec.ts` | CREATE | Proofs |

### NOT Building
- Section 10 has no L items.
- Exam plans (10b). Terms, questions, summaries, tests, anything with AI (10c).
- Streaks, points, daily goals, "you missed 3 days", a statistics page.
- Shared decks (PRD), pictures or sound on cards, importing cards, a full text search over notes.
- Answers given while the PC is off. 05b's rule stands: changes are never kept on the phone.
- A sound or message when the time is up. The student is looking at the screen (05b).

### Step-by-Step Tasks

#### 10a, Task 1: Pause, extend, stop (S10-02, S10-03, S10-05)
- **ACTION**: Write migration `0017`. Add `pause_block`, `resume_block` and `extend_block` to `block_actions.rs`. Build `study_timer.rs`.
- **MIRROR**: BLOCK_ACTIONS, MIGRATION_PATTERN
- **IMPLEMENT**, pure: `studied_seconds(started_at, paused_seconds, paused_at, now)` = (`paused_at` or now) minus start, minus `paused_seconds`, never below 0. Example: started 12:00, paused 5 minutes once: at 1:00 it is 55 minutes. Paused again at 12:30: it stays at 25.
- **IMPLEMENT**: pausing twice, or resuming without a pause, changes nothing. An answer ends a pause. `suggest_minutes` (05b) uses `studied_seconds`. A pause never leads to a question and is never counted anywhere.
- **IMPLEMENT**, `extend_block(db, id, minutes, now)`, +10, +20 or +30: only a started block without an answer. The new end is the later of its end and now (rounded up to 5), plus the minutes. It pins the block, like `move_block`, and returns the same warnings: "Stats starts at 1:30", "10 minutes over today's limit". It never refuses. The block may become longer than 90 minutes, because it is the student's own.
- **What the planner does with it**: `need` stays the same. A longer block now means shorter blocks later (04a, step 1). If the work itself grew, that is "more time" at the end.
- **IMPLEMENT**, S10-03: [Finish] opens `AnswerBlock` (04b) with the studied minutes. "Done", "I need more time" with minutes, "I didn't get to it". No other question, and no second place to answer.
- **IMPLEMENT**, `rhythm_phase(studied_seconds, rhythm)`, pure: 25 and 5: second 1,499 is work with 1 left, 1,500 is a break with 300 left, 1,800 is work again. It only changes the words on the screen: "Break until 12:30". Breaks count as part of the block, as they do in the plan.
- **GOTCHA**: a pause that is forgotten: after 2 hours the screen says "Paused since 12:30. [Go on] [Finish]". The 04b question after the block's end comes as for any block.
- **VALIDATE**: each number above; pause on the phone, resume on the PC; reload while paused; extend into a class, over the limit, twice; undo of an extension; an old block (refused).

#### 10a, Task 2: Everything on one screen (S10-01, "tap to studying in under 10 seconds")
- **ACTION**: Build `StudyMaterial.tsx`. Extend `StudyView`.
- **MIRROR**: STUDY_VIEW, LECTURE_VIEW
- **IMPLEMENT**: `StudyView` gets `goal`, `timer { studied_seconds, paused_at, phase, next_phase_in_seconds }`, `material: Option<{ material_id, from, to }>`, `lectures: Vec<{ meeting_id, label }>` and `notes`.
- The page only counts on from `studied_seconds`, and asks again when the phase ends, after a pause and when it is looked at again. It works out no phase by itself.
- **IMPLEMENT**, `goal`: the block's `purpose`. With a slide range: "Go through slides 14 to 31".
- **IMPLEMENT**, `material`, the first that fits: a confirmed file of the block's lecture that the app has read, its first slide in the range; the student's own notes file; else null. It is drawn by `MaterialPage` of 06a, not by a second viewer. A likely file stays a link with "Maybe".
- **IMPLEMENT**: the material is loaded before [Start] is tapped. Under a file that can't be drawn stand its text and [Open in Canvas].
- **IMPLEMENT**: **the link of a quiz or exam itself is never the material**, and [Start] never opens it. It stands below as "Quiz page in Canvas" (S10-41, see 10c).
- **GOTCHA**: with the PC off there is only what 05b keeps: goal, time and Canvas links.
- **VALIDATE**: reading, assignment, catch-up, exam and quiz block; likely slides only; no file; a 90-page file is usable within 3 seconds on the PC; Playwright counts one tap from Today to a running timer with the slide in view.

#### 10a, Task 3: Notes (S10-04)
- **ACTION**: Build `notes.rs` and `NoteBox.tsx`.
- **IMPLEMENT**: `study_note`: `id` (made by the page), `course_id`, `meeting_id`, `task_id`, `block_id`, `text` (up to 20,000 letters), `created_at`, `updated_at`, `removed_at`. The block's lecture is filled in. Several lectures: the first, with a choice. No lecture: it belongs to the task.
- **IMPLEMENT**: saved 1 second after the last key and when the page is left. "Saved" or "Not saved. Your PC can't be reached. [Try again]". The text stays in the field. Each save sends the `updated_at` it knows. If another device saved since: "This note was changed on another device. [Use mine] [Use the other]", with both shown.
- **IMPLEMENT**: the lecture page (06b) shows its notes, and `LectureView` gets `typed_notes: Vec<{ id, text, updated_at }>`. [Remove] has undo.
- **GOTCHA**: a note is private text. It goes to no message, no AI prompt and not into `/api/today`.
- **VALIDATE**: typing for 10 seconds gives few saves and the last text; two devices; PC not reachable; a cancelled class keeps its notes; the text `<script>` is shown as text.

#### 10a, Task 4: Cards (S10-21 by hand, S10-26)
- **ACTION**: Build `study_items.rs`, `CardForm.tsx`, `CardList.tsx`, `plain_notation.rs`, `card_file.rs`.
- **MIRROR**: STUDY_ITEM, ACTIVITY_PATTERN
- **IMPLEMENT**: a card has a front (300 letters) and a back (1,000). [Make a card] on the study screen fills in lecture and slide. Marked text of a note becomes the back. Edit and [Remove] have undo. An edit keeps the review dates. Cards are listed by course and lecture.
- **IMPLEMENT**, notation, `to_plain_notation(text)`, pure: `x^2` to x², `H_2O` to H₂O, `SO_4^{2-}` to SO₄²⁻, `10^{-3}` to 10⁻³, `\frac{a}{b}` to (a)/(b), `\sqrt{n}` to √(n), Greek letters, arrows, ≤ ≥ ≠ ≈ ±. It returns `is_plain: false` when a command, brace or `^` is left, such as `\int` or `e^{x}`. Then the text stays as typed, and the form says "This formula can't be shown nicely. Link the slide instead."
- **Why no math library**: the original slide is one tap away and shows every formula exactly. React shows our result as text, so nothing on a card can become HTML. [KaTeX](https://katex.org/docs/security) is the fallback if real use shows that this is not enough. It needs limits for untrusted text (`trust` false, `max_expand`, `max_size`) and a check against our security header.
- **IMPLEMENT**, export for one course or all: a `.txt` file, UTF-8, first lines `#separator:tab`, `#html:false`, `#columns:Front	Back	Source`. **Every** field stands in double quotes, quotes inside are doubled. So a card that begins with `#` is not read as a comment. Removed cards are left out. The file is made in Rust. In the PC window it is saved to `exports\` in the data folder and [Open the folder] shows it (`pc_only`, like 01a's export). The phone doesn't offer it. Nothing is sent anywhere.
- **GOTCHA**: file names of courses go through the same clean-up as in 06a.
- **VALIDATE**: the notation table and `file_name`, `x_i`, `a<b` (unchanged); export of a card with a tab, a line break, quotes and `#`; by hand once: import into Anki, if the user has it.

#### 10a, Task 5: What comes back when (S10-22, S10-23)
- **ACTION**: Build `review_schedule.rs`, `reviews.rs`, `ReviewPage.tsx`.
- **MIRROR**: REVIEW_SCHEDULE
- **IMPLEMENT**, `after_answer`:

| Answer | Then |
|---|---|
| Missed | `gap_days` 3, back in 3 days, or on the day already set if that is still to come and sooner. `was_missed`. |
| Known, on or after its day, or never answered before | The first gap that is longer than both the old gap and the days since the last answer. None is: 60. |
| Known before its day | Its day and gap stay. Only `last_on` becomes today, or a card asked early for an exam would be asked again at once. |

- A new card starts with `gap_days` 3 and is due the next day.
- **Worked cases**, day 0 is Mon Oct 5:

| Case | Result |
|---|---|
| Missed on Monday (the PRD's story) | Back on **Thursday, Oct 8**. Known there: 7 days, Thu Oct 15. Then 14, 30, 60, 60. |
| Known at the first try on Monday | Mon Oct 12 |
| Gap 7, known after a break of 40 days | 60. It was remembered for 40 days, so 14 would be a waste. |
| Gap 7, asked again after 2 days: known / missed | Still Oct 12 / back in 3 days |
| Gap 60, missed | 3 |

- **IMPLEMENT**, `pick_reviews`: due are all items whose day has come, plus items of an exam in the next 7 days that were not answered for 3 days. Order: the nearest exam first, then missed last time, then the longest overdue **compared with their gap**, then the oldest day, then `id`. At most 2 for each minute of `review_minutes`, so 20.
- **IMPLEMENT**, the session: front, [Show the answer], [Missed it] or [Knew it], [Undo] for the last one. Missed ones are shown once more at the end. That second look is not stored, so it can't move the date. After 10 minutes: "That's 10 minutes. [Stop] [Finish these 4]".
- **IMPLEMENT**, a live exam (S10-41): while an exam of a course is on (`exam_slot`), all cards of that course are left out. 10c adds the rules for the AI and for online quizzes.
- **IMPLEMENT**, after a break: the most useful 20, and the line "The others wait. Nothing to catch up on." The number that waits is not shown.
- **Tried** with a throwaway JavaScript version, 80% known: 300 cards waiting after a break were worked off in 21 days at 20 a day, and only few came due again meanwhile. 6 new cards on each weekday stay within 10 minutes for about 6 weeks, then a pile of up to 128 waits. 10 new ones a day are too many. So the card list says once, from 30 new cards in a week: "10 minutes a day hold about 6 new cards a day." 10c never puts questions into the reviews by itself.
- **GOTCHA**: a repeated tap sends the same `review_id`, and the second insert changes nothing. Two devices with the same card open: the second answer counts as "before its day".
- **VALIDATE**: both tables; order with each rule alone; an exam in 7 days with 10 known cards (each asked every 3 days, not daily); a clock change; 300 waiting; the property "missed never comes back later than known" on 1,000 made-up histories; undo.

#### 10a, Task 6: Ten minutes of the day, and the phone (S10-23, offline)
- **ACTION**: Update `build_input.rs` and the four files that show or write a limit, `today.rs`, `offline-rule.ts`, `service-worker.ts`.
- **MIRROR**: MAKE_PLAN, OFFLINE_COPY
- **IMPLEMENT**: `build_input` lowers the `limit` of each day by `review_minutes`, never below 0, from the day after the first item entered the reviews, as long as at least one is in them. So blocks and reviews together keep the daily limit, and `make_plan` and its rules don't change. The first card made today can't push out tonight's block.
- **Why not a work item**, as 04a's note suggested: ten minutes would need a shortest length of their own in every rule, and a fixed clock time that nobody needs. Reviews fit into any gap.
- **GOTCHA**: numbers taken from the plan are then `review_minutes` too low. Whatever writes `day_limit` from them (04b: raise the limit, extra time; 08a: `raise_limit` from an offer) adds the minutes again, and the student only ever sees and types the whole limit. Otherwise "study 4 h 30 on Wed" would give 4 h 20, and the work still would not fit.
- **GOTCHA**: lower `limit`, don't raise `used`. In the trial a raised `used` made every empty day look partly full, weekdays more than weekends, and moved homework to Saturday for no reason.
- **IMPLEMENT**, Today: `reviews: Option<{ count, minutes }>`, one line under the blocks. Not on a day with a limit of 0 (sick, away), and gone when today's are done. It is never NEXT, and there is no message for it. The words of the cards are not in `/api/today`.
- **IMPLEMENT**, offline: `GET /api/study/reviews` becomes the second answer the phone keeps, by the rule for `/api/today`: from the network if there is one, else the kept one, marked with its time. The page asks for it whenever Today is loaded. Without the PC: "Can't reach your PC. You can read today's cards. Answers aren't saved." The two answer buttons are gone, only [Next] is there. The same cards are still due when the PC is back.
- **GOTCHA**: 403 and [Forget this phone] delete this copy too. Notes and slides are never kept.
- **GOTCHA**: with the PC off, the kept cards would still be open during an exam. The answer carries the times of today's exams for each course, and the page hides that course's cards then.
- **VALIDATE**: 04a's 13 rules with random `review_minutes`; the first card made while tonight's block stands; `review_minutes` 0; sick day; an accepted raise leaves nothing short, with reviews on; kept cards during an exam; Playwright with `test-app`'s listener stopped: read, no answer possible, nothing new in the phone's storage; other `/api` answers are still refused by `offline-rule.ts`.

#### 10a, Task 7: Closing checks
- **ACTION**: Write `section-10a.spec.ts`, and the steps for the user in Settings.
- **IMPLEMENT**, the story, with a moving clock: Monday [Start], slide in view, pause, +10 into a class (warning), a note, two cards, [Finish] with more time, new plan. Tuesday both cards, one missed and one known. Friday the missed one is back. Then 40 days away.
- **By the user**, noted in `docs/results/10-results.md` with course aliases only: from tap to reading the slide, five times, on PC and phone (under 10 seconds); two weeks of cards: did missed ones come back on their day, did 10 minutes hold?
- **VALIDATE**: the story passes; all five times under 10 seconds.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S10-01 material, goal, timer on one screen | 2 | One tap, slide in view |
| S10-02 pause, extend, stop early | 1 | Timer numbers, extension |
| S10-03 how did it go, what is left; planner uses it | 1 | Story: "more time" gives a new plan |
| S10-04 note on the lecture | 3 | Lecture page shows it |
| S10-05 (S) rhythms | 1 | `rhythm_phase` |
| S10-21 cards by hand, editable | 4 | Form, edit. From terms: 10c. |
| S10-22 missed sooner, known later | 5 | Both tables |
| S10-23 about 10 minutes, inside the limit | 5, 6 | 20 cards, rule 2 of 04a |
| S10-26 (S) export | 4 | File table |
| S10-41 no help with a live exam (cards, material) | 2, 5; 10c, 1 | Exam on now, quiz block |
| Edge: math and chemistry notation | 4; 10c, 3 | Notation table |
| Edge: hundreds of reviews after a break | 5 | 300 waiting |
| Done: tap to studying under 10 seconds | 2, 7 | Playwright, by the user |
| Done: missed questions come back on schedule | 5, 7 | Monday to Thursday, by the user |
| All others | [10b](#part-10b-exam-plans), [10c](#part-10c-study-help-from-the-ai) | Trace tables there |

### Validation Commands
As in [part 01a](01-canvas-connection.plan.md#part-01a-foundation): `npm run check`, `npm test`, `npm run build`, `npm run test:e2e`, `npm run audit`. No test needs the internet or Ollama.

`architecture.rs` also fails if SQL outside `crates/engine/src/study` names `study_item`, `study_review` or `study_note`, or if `crates/engine/src/study` uses `scores.rs` or `course_grades.rs` (migrations and backup excepted).

### Acceptance Criteria
- [ ] Every trace row passes, and the two-owner tests of 01b cover the new routes
- [ ] The first and last "Done when" lines in the PRD are ticked with the user's notes

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Cards are made and never reviewed | High | Medium | One line on Today, 10 minutes, no guilt. If unused after two weeks, ask the user. |
| Fixed gaps are not the best ones | Medium | Low | Every answer is stored, so another schedule can start from the same history |
| A slide file is slow to draw | Medium | Medium | Only the visible page is drawn, [Open in Canvas] stays |

### Notes
- **For 10b**: give `pick_reviews` the exams and the ids of their items. Mixed review opens `/study/reviews?exam=<task_id>`.
- **For 10c**: `term` and `question` are rows of `study_item`. `next_on` stays null until the student answers one or adds it.
- **For Section 11**: cards and notes are personal text, so export and "delete everything" must include the three tables.
- **Confidence**: 9 out of 10 for the timer and the schedule, which were tried. 7 out of 10 that cards are used after two weeks.

## Part 10b: Exam plans
### Summary
Every exam gets a page with its date, place, format, allowed materials and a checklist of topics. The student rates each topic. The planner of Section 4 still decides **when** exam study happens and how long, exactly as before. This plan only decides **what** goes into each of those blocks: weakest topics first, then a practice exam, then a mixed review at the end. So there is no second scheduler, and the daily limit holds by itself. Nothing here uses AI.

### User Story
As a student, before the midterm there is already a plan covering every topic, and it starts with what I know least.

### Problem -> Solution
"Study for Midterm 2, day 2 of 5" leaves the hard part to the student -> "Transport, energy, enzymes", with the slides of those lectures.

### Metadata
- **Complexity**: Medium (about 16 small files)
- **Source PRD**: [docs/prd/10-study-mode.md](../prd/10-study-mode.md): S10-30 to S10-34, S10-36, the example exam plan, two edge cases, the third "Done when" line
- **Needs first**: [10a](#part-10a-focus-sessions-notes-cards-and-reviews), [07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), [06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), [04b](04-planner.plan.md#part-04b-living-with-the-plan)
- **Part 9 proofs**: none are assigned to Section 10

### What Section 0 decides
| Result | What changes here |
|---|---|
| 0B under 4: lectures can't be matched | Topics come from the syllabus schedule and from typing. They have no slides until the student adds a file. |
| 0A: calendar events or modules can't be read | Practice exams and review sessions are added by hand |

### UX Design
```
BIO MIDTERM 2    Thu, Oct 22, 11:00 am    20% of the grade          THE PLAN   6 h over 5 days
 Room 12  ·  Format: [not known, add]                                Sat  membranes, transport
 Allowed: "One page of notes, both sides."  syllabus p. 3            Sun  transport, energy, enzymes
 Covers: lectures 9 to 16   from the syllabus, p. 4  [Change]        Mon  lecture 13 (missed), respiration
                                                                     Tue  practice exam, Week 8 module
 TOPICS                       How sure are you?                      Wed  mixed review, 60 min, then stop
  Membranes      lecture 9    [Weak] [Okay] [Strong]                 Office hours Monday 2:00, before the exam
  Transport      lecture 10   [Weak] [Okay] [Strong]                 Review session Tue 5:00 pm [Add to busy times]
  Energy         lecture 11   [Weak] [Okay] [Strong]
  Enzymes        lecture 12   [Weak] [Okay] [Strong]                TO STUDY WITH
  Lecture 13     missed       not caught up   [Open]                 Practice exam 2.pdf   Week 8 module
  Respiration    lectures 14 to 16                                   Study guide midterm 2.pdf
  [Add a topic]                                                      [Add a file]
```
| Touchpoint | Behavior |
|---|---|
| Way in | The exam on the course page, the calendar, its blocks, and from 14 days before in "Needs you", only if the coverage is not known |
| Block | "Bio midterm 2: membranes, transport, day 1 of 5" |
| Block, brief, message | Topic names only. "Weak" and "missed" are never in them. |
| More than 3 topics in a block | "membranes, transport, energy and 4 more". The study screen lists all, with minutes. |

### Mandatory Reading
[Part 04a](04-planner.plan.md#part-04a-making-the-plan): MAKE_PLAN, STUDY_BLOCK, Tasks 3, 4, 7. [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan): REPLAN_PATTERN, Tasks 1, 4, 7. [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), Task 4 (`exam_slot`). [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link): FACT_MODEL, TASK_VIEW, QUESTION_CONTRACT, Task 1. [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides): LECTURE_VIEW, Task 7. [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up): CATCH_UP. [Part 10a](#part-10a-focus-sessions-notes-cards-and-reviews): REVIEW_SCHEDULE.

### External Documentation
No external research needed. The reasons for spreading and mixing are in [10a](#part-10a-focus-sessions-notes-cards-and-reviews). No new library.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: MIGRATION_PATTERN, ACTIVITY_PATTERN, TEST_STRUCTURE (01a), FACT_MODEL, QUESTION_CONTRACT (02b), STUDY_BLOCK (04a), REPLAN_PATTERN (04b). This plan adds one, also **planned, not yet real code**.

#### EXAM_PLAN
```sql
CREATE TABLE exam_topic (
  owner_id TEXT NOT NULL REFERENCES owner(id), id TEXT NOT NULL,
  task_id TEXT NOT NULL, natural_key TEXT NOT NULL,       -- "title:<normalized>", "class:<meeting_id>", "chapter:5", "own:<id>"
  title TEXT NOT NULL, position INTEGER NOT NULL,         -- order in the course
  rating TEXT,                                            -- weak | okay | strong | null
  is_left_out INTEGER NOT NULL,                           -- the student's own choice, never undone by the app
  PRIMARY KEY (owner_id, id), UNIQUE (owner_id, task_id, natural_key),
  FOREIGN KEY (owner_id, task_id) REFERENCES task(owner_id, id)
) STRICT;
CREATE TABLE exam_topic_class (owner_id TEXT NOT NULL REFERENCES owner(id), topic_id TEXT NOT NULL, meeting_id TEXT NOT NULL,
  PRIMARY KEY (owner_id, topic_id, meeting_id), FOREIGN KEY (owner_id, topic_id) REFERENCES exam_topic(owner_id, id)) STRICT;
CREATE TABLE exam_block_part (                            -- what is in each block. Rewritten until the block has ended.
  owner_id TEXT NOT NULL REFERENCES owner(id), block_id TEXT NOT NULL, position INTEGER NOT NULL,
  part TEXT NOT NULL, topic_id TEXT, minutes INTEGER NOT NULL,                           -- topic | practice_exam | mixed_review
  PRIMARY KEY (owner_id, block_id, position)) STRICT;
```
```rust
// crates/rules/src/study/fill_exam_blocks.rs - pure
pub struct ExamTopic { pub id: Id, pub position: u32, pub rating: Option<Rating>, pub is_missed: bool, pub minutes_done: u32 }   // Weak | Okay | Strong
pub struct ExamPart { pub is: PartKind, pub topic_id: Option<Id>, pub minutes: u32 }                     // Topic | PracticeExam | MixedReview
pub fn fill_exam_blocks(blocks: &[(Id, u32)], topics: &[ExamTopic], has_practice_exam: bool) -> BTreeMap<Id, Vec<ExamPart>>;
    // blocks: id and minutes of those still to come, in order of time
// crates/rules/src/study/read_covers.rs - pure
pub enum CoverPart { Numbers { kind: CoverKind, numbers: Vec<u32> }, All, SinceLast }                    // Lecture | Chapter | Week | Unit | Module
pub fn read_covers(text: &str) -> (Vec<CoverPart>, bool);                                                // the bool: is it sure
// crates/engine/src/study/exam_plan.rs - the only code that touches the three tables
pub fn get_exam_plan(db: &OwnerDb, task_id: &Id, now: Timestamp) -> Result<Option<ExamPlanView>>;
pub fn refill_exam(db: &OwnerDb, task_id: &Id, now: Timestamp) -> Result<()>;                            // writes exam_block_part and the purpose
pub fn topics_of_exam(db: &OwnerDb, task_id: &Id) -> Result<Vec<TopicLectures>>;                         // { topic_id, meeting_ids }. 10c reads this
```

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/migrations/0018-exam-plans.sql` | CREATE | The three tables |
| `crates/rules/src/study/`: `fill_exam_blocks.rs`, `read_covers.rs`, `find_exam_files.rs` | CREATE | Pure rules |
| `crates/engine/src/study/`: `exam_plan.rs`, `exam_topics.rs`, `exam_questions.rs`; `reviews.rs`, `routes.rs` | CREATE; UPDATE | Behavior; exam items first |
| `crates/rules/src/knowledge/field_schemas.rs`, `crates/engine/src/knowledge/tasks.rs` | UPDATE | Fields `exam_format`, `exam_allowed`; `TaskView.exam_format`, `exam_allowed` |
| `crates/engine/src/planner/save_plan.rs`, `crates/rules/src/planner/describe_block.rs`, `crates/engine/src/materials/block_links.rs` | UPDATE | Call `refill_exam`; the exam row; the links of the topics |
| `src/web/study/`: `ExamPage.tsx`, `TopicList.tsx`, `ExamPlanList.tsx` | CREATE | Screens |
| `tests/rules/study/`, `tests/e2e/section-10b.spec.ts` | CREATE | Proofs |

### NOT Building
- A planner for exams. No clock time, day or length is decided here.
- Changing the time for an exam from the number or rating of topics. It would move other work with each tap on "Weak".
- Topic plans for quizzes. A quiz keeps 04a's line. Its `covers` text stands there as before.
- Topics found by AI. The syllabus and the lectures have them.
- The mixed practice test (10c). Sorting by "points at stake" (09b): all topics of an exam share the same points.

### Step-by-Step Tasks

#### 10b, Task 1: What is known about the exam (S10-30)
- **ACTION**: Write migration `0018`, the two fields, and the head of `ExamPage.tsx`.
- **MIRROR**: FACT_MODEL
- **IMPLEMENT**, each line with its source, or "not known, add":

| Line | From |
|---|---|
| Date, time, place | `TaskView.due`, `exam_slot`, `place`. A conflict shows both, as everywhere. |
| Share of the grade | `weight_percent`, or "about" from the group (04a) |
| Format ("40 multiple choice") | `exam_format`, typed by the student |
| Allowed | `exam_allowed`, else the quotes of the policies `materials` and `exam_rules` of the course, marked "for the whole course" |
| Covers | `covers` (Task 2) |

- **GOTCHA**: "allowed" is shown as a quote or as the student's words, never as the app's own statement. A wrong "calculator allowed" would hurt.
- **VALIDATE**: each line known and unknown; an exam with two dates; undo.

#### 10b, Task 2: What it covers (S10-31, "coverage unknown")
- **ACTION**: Build `read_covers.rs`, `exam_topics.rs`, and the question `exam_covers`.
- **MIRROR**: QUESTION_CONTRACT
- **IMPLEMENT**, `read_covers(text)`, by fixed patterns. `is_sure` only if **every** word was understood:

| Text | Read as |
|---|---|
| "lectures 9 to 16", "Chapters 4-6", "Ch. 4, 5 and 7", "weeks 5-8" | those numbers, sure |
| "chapters 1 through 3 and lectures 1-8" | both, sure |
| "cumulative", "all material" | all, sure |
| "everything since the last exam" | since_last, sure (tried before "everything") |
| "Lectures 9-16, plus the lab manual", "chapters 4-6 (20%)" | the numbers, not sure |
| "chapters 4 to 6 except 5.2", "chapter 4.2", "lecture 16 to 9", "membranes and transport" | nothing |

  Tried on 18 texts, these among them: none was read wrongly.
- **IMPLEMENT**, from parts to lectures: lecture numbers by `LectureView.number`; weeks by the class days; chapters by the lecture's topic, reading or confirmed file name. A chapter without a lecture becomes a topic "Chapter 5" of its own. A unit or module counts as not sure.
- **IMPLEMENT**, nothing known or not sure: the plan **assumes** all lectures after the day of the course's last exam up to the day before this one (the first exam: from the start of the course), and asks from 14 days before:

  "What does Bio midterm 2 cover?" [Everything since midterm 1: lectures 9 to 16] [The whole course] [Choose lectures] (`path` to the exam page)

  The page says "Assumed" until it is answered. `expires_on` is the exam's day. The answer is saved as the student's `covers`, so it survives syncs. New words from a source ask again.
- **IMPLEMENT**, topics: one for each different lecture topic. Neighboring lectures with the same topic share one ("Respiration, lectures 14 to 16"). A lecture without a topic is "Lecture 13 (Oct 13)". Labs only if the student adds them. Cancelled classes never.
- **IMPLEMENT**, kept fresh on the areas `course`, `meetings`, `materials`, `attendance`: only rows the app made come and go. A rating stays with its `natural_key`. Topics typed by the student and `is_left_out` are never touched. A topic whose lecture vanished but that has a rating stays, marked "no lecture".
- **VALIDATE**: the table; two exams in a course; topics that move one class on (06b); rename; a final with "cumulative"; no lectures at all (only typed topics); undo of each tap.

#### 10b, Task 3: What goes into each block (S10-32, S10-33)
- **ACTION**: Build `fill_exam_blocks.rs` and `refill_exam`.
- **MIRROR**: EXAM_PLAN, MAKE_PLAN
- **What the planner gets**: the same single item as before, `task:<exam_id>`, 360 minutes, `every_day` (04a, Task 3). Nothing new.
- **IMPLEMENT**, `fill_exam_blocks`:
```
1  two blocks or more:                      the last one is mixed review
2  a practice exam is known, four or more
   blocks, and the one before it has 45+:   that one is the practice exam
3  study time = the minutes of all other blocks, plus the minutes already spent on topics
   parts: missed and never caught up 3, weak 3, not rated 2, okay 2, strong 1
   a topic's minutes = its share of the study time, minus what it already got, not below 0
4  order: weak, not rated, okay, strong. Then by position in the course.
5  lay the topics end to end over the blocks, rounded to 5. A piece under 10 minutes at a block's edge is
   left out if most of the topic is in the other block. A topic too small for 5 minutes stands where it falls.
```
- One block only: all topics, weakest first. No block: the page lists the topics under "No time found", and `does_not_fit` (04b) has asked already.
- **IMPLEMENT**, missed lectures: `list_catch_ups` for the course. `dropped`: `is_missed`, "you missed this". `open` or `waiting`: it has a catch-up block of its own before the exam (07b), so it counts as not rated, with "catch-up Tue 1:10 pm". `done`: a normal topic. So the time isn't planned twice. A topic of several lectures counts as missed if one of them is, and the page names that one.
- **IMPLEMENT**, `refill_exam` runs after every saved plan, and after a rating, a topic or a practice exam changed. It writes only `exam_block_part` and `purpose` of blocks that have not ended. **A rating never moves a block.** `minutes_done` is the sum over blocks answered "done" or "more time", each part scaled to the real minutes. A block that was "not done" gives its topics back by itself.
- **Worked example**, the PRD's Bio midterm 2, Thu Oct 22, 11:00 am, planned on Mon Oct 12. Reviews are on, so the limits are 170 and 230 minutes. Chem homework of 2 h and a reading of 45 min are planned on Oct 13 to 15. Lecture 13 was missed and its catch-up dropped.

| Day | Block (04a) | Parts | In it |
|---|---|---|---|
| Sat Oct 17 | 12:00, 75 min | weak 3, weak 3 | membranes 45, transport 30 |
| Sun Oct 18 | 12:00, 75 min | 3, 2, 2 | transport 15, energy 30, enzymes 30 |
| Mon Oct 19 | 12:00, 75 min | missed 3, 2 | lecture 13 45, respiration 30 |
| Tue Oct 20 | 12:15, 75 min | - | practice exam from the Week 8 module |
| Wed Oct 21 | 12:00, 60 min | - | mixed review, then stop |

  225 minutes of topics, 15 parts, 15 minutes each. In all 360 minutes, 6 hours over 5 days, never over 75 a day. The PRD's sketch has 45 minutes on Wednesday. Ours has 60, because Section 4 rounds the first days up to 75. "Then stop": nothing for this exam is planned after it.
- **Tried** with the throwaway planner of 04a, 07b and 09b: the example above; and 20,000 made-up exams with 1 to 8 blocks and 1 to 40 topics: every topic without study time so far got a place, and no block was empty.
- **IMPLEMENT**, too many topics: under 15 minutes for each topic, the page says "30 topics in 3 h 45 is about 7 minutes each. [Plan 2 more hours]". This sets the student's estimate, and the planner does the rest.
- **GOTCHA**: a practice exam of 75 minutes for a 50-minute exam is fine. For a 3-hour final it is a part. The line says "practice exam, as far as you get".
- **VALIDATE**: the example; the 20,000 exams; change a rating (same block times to the minute); answer Saturday "not done" (its topics come first again); a pinned block; an exam that moves by a week; `practice exam` found on the last day (too late, nothing changes for blocks that ended).

#### 10b, Task 4: Three exams in one week
- **ACTION**: Add the case to `section-10b.spec.ts` and to the `make_plan` tests.
- **Nothing new is built.** Three exams are three items that share the daily limit. Earlier deadlines are placed first, and days before the calm days are used when later ones are full (04a, steps 2 and 3).
- **Worked example**, tried the same way, planned on Mon Oct 12: Stats Wed Oct 21, 2:00 pm (15%), Bio Thu Oct 22, 11:00 am (20%), Chem Fri Oct 23, 10:00 am (15%), 6 hours each:

| | Fri 16 | Sat 17 | Sun 18 | Mon 19 | Tue 20 | Wed 21 | Thu 22 |
|---|---|---|---|---|---|---|---|
| Stats | 75 | 75 | 75 | 75 | 60 | exam | |
| Bio | | 75 | 75 | 75 | 75 | 60 | exam |
| Chem | | | 80 | | 35 | 90 | 90 + 65 |
| Together | 75 | 150 | 230 | 150 | 170 | 150 | 155 |
| Limit without reviews | 170 | 230 | 230 | 170 | 170 | 170 | 170 |

  All 18 hours fit. Chem gets: Sun membranes, transport; Tue energy; Wed enzymes, 13, respiration; Thu practice exam, then mixed review.
- **With half the limit** (90 and 120 a day): Stats and Bio, the first and the heaviest, get all their 6 hours, Chem is 2 h 20 short. The app asks once (`does_not_fit`, 04b), with "More time on Thu Oct 22" or "Chem with 3 h 40". Every topic of Chem is still in its three blocks.
- **VALIDATE**: both tables; no day over its limit; each exam page shows its own plan.

#### 10b, Task 5: What the course offers for it (S10-34), and afterwards (S10-36)
- **ACTION**: Build `find_exam_files.rs`, `exam_questions.rs`.
- **IMPLEMENT**, `find_exam_files`, by words in the file name, title or module: practice, sample, old, past or mock, together with exam, midterm, final or test: a practice exam. "Study guide", "review sheet", "exam review", "topics list": a guide. The number must fit (`title_parts`, 02b): "Practice midterm 1" is not for midterm 2. Without a number, the module name or posting day must lie between the last exam and this one. Otherwise: "Maybe: ..." [Use it], and only then does step 2 of Task 3 count it.
- **IMPLEMENT**, review sessions and office hours: events (`list_calendar`, kind `event`) with "review session" or "exam review" in the days before; office hours as 07b shows them, only those before the exam. [Add to busy times] is 03a's button. Nothing blocks time by itself.
- **IMPLEMENT**, links of an exam block (06b's `links_for_block`, the exam row): the slides of its topics in order, for a practice exam its file, for mixed review `/study/reviews?exam=<task_id>`. The exam's own Canvas page stands last, and is never the material (10a, Task 2).
- **IMPLEMENT**, after the exam, `exam_over:<task_id>`, from its end for 7 days: "How was Bio midterm 2, and was the study time right?" [Too little time] [About right] [Too much] [Skip]. An optional line of text is kept on the exam page. The app never asks for the grade here.

| Answer | Then |
|---|---|
| About right | `time_sample` (04b) with the minutes studied |
| Too little | The minutes times 1.25, rounded up to 5 |
| Too much | The minutes times 0.8 |

- **IMPLEMENT**, using it at once: `learned_estimate` needs three samples, and few courses have three midterms. So after "too little" or "too much", if the course has another midterm without an estimate of the student's own: "You studied 6 h and wanted more. Plan 7 h 30 for midterm 3? [Yes] [Leave it at 6 h]". Never for a final, which is another kind of work.
- **GOTCHA**: under 10 minutes studied writes no sample (04b).
- **VALIDATE**: 12 file names, half of them traps ("Exam rules.pdf", "Practice problems 3", "Final project guide"); a session after the exam (left out); each answer; undo; a skipped question never returns.

#### 10b, Task 6: Closing checks
- **ACTION**: Write `section-10b.spec.ts`: the Bio example from the syllabus words to the answered blocks, then lecture 13 is marked missed on Oct 13 and dropped on Oct 16, a rating changes on Sunday, Monday is a sick day, and the exam ends.
- **By the user**, in `docs/results/10-results.md`: one real exam. Is every topic of the professor's list on the page? What had to be added by hand? Does each day stay within the limit? Would the student follow this order?
- **VALIDATE**: the story passes; the user ticks "covers every listed topic and fits the daily limit".

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S10-30 date, place, format, allowed, coverage | 1, 2 | Lines known and unknown |
| S10-31 checklist with a rating for each topic | 2 | Topics from syllabus and lectures |
| S10-32 spread, weakest first, mixed review last | 3 | Bio example, 20,000 exams |
| S10-33 missed and never caught up | 3 | Lecture 13: dropped, open, done |
| S10-34 (S) practice exams, guides, sessions | 5 | File names |
| S10-36 (S) how did it go, was the time right | 5 | Answer table |
| Edge: coverage unknown | 2 | Assumed, asked once |
| Edge: three exams in one week | 4 | Both tables |
| Edge: a course without slides | 2, 3 | Typed topics only |
| Example exam plan in the PRD | 3 | Same topics on the same days |
| Done: covers every listed topic, fits the limit | 3, 6 | Property test, by the user |
| All others | [10a](#part-10a-focus-sessions-notes-cards-and-reviews), [10c](#part-10c-study-help-from-the-ai) | Trace tables there |

### Validation Commands
As in [part 01a](01-canvas-connection.plan.md#part-01a-foundation): `npm run check`, `npm test`, `npm run build`, `npm run test:e2e`, `npm run audit`. No test needs the internet or Ollama.

`architecture.rs` also fails if `crates/engine/src/study` uses `make_plan.rs`, `plan_with_wishes.rs` or `plan_with_extra.rs`, or if SQL outside `crates/engine/src/study` names an `exam_` table (migrations and backup excepted).

### Acceptance Criteria
- [ ] Every trace row passes, and the two-owner tests of 01b cover the new routes
- [ ] The plan of a week with an exam has the same blocks as before this plan was built, only with better words
- [ ] The third "Done when" line in the PRD is ticked with the user's notes

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| The assumed coverage is wrong and nobody answers | Medium | High | "Assumed" on the page and in the first exam block, one question from 14 days before |
| Topics from the syllabus are too coarse ("Unit 2") | Medium | Medium | Lectures are listed under each, topics can be added and renamed |
| 6 hours are too few or too many | High | Medium | The estimate can be changed, Task 5 learns |

### Notes
- **For 10c**: questions of an exam are those with a `meeting_id` in `topics_of_exam`. The mixed test may offer "Mark energy as weak", which is a normal rating with undo.
- **For Section 11**: ratings and "missed" are personal. They stay out of messages, like absence counts.
- **Confidence**: 9 out of 10 for the filling, which was tried. 7 out of 10 for topics on real courses, which depends on 0B.

## Part 10c: Study help from the AI
### Summary
For a lecture with slides, the local AI proposes key terms, a short summary and practice questions. Code throws away everything whose quoted words are not on the slide. What is left stays **switched off until the student has judged it**: on 5 real decks, at least 9 in 10 questions must be correct and answerable from their slide. A switch for each course turns all of this off, chat's explain included. Everything made by the AI says so, and its slide is one tap away.

### User Story
As a student, I get quizzed on what I studied before I forget it, and I can see on which slide each answer stands.

### Problem -> Solution
A small model writes questions that sound right and are sometimes wrong -> quotes checked by code, a gate judged by the student, and one tap that removes a bad question for good.

### Metadata
- **Complexity**: Large (about 26 small files)
- **Source PRD**: [docs/prd/10-study-mode.md](../prd/10-study-mode.md): S10-10 to S10-12, S10-20, S10-21 (from terms), S10-24, S10-25, S10-35, S10-40 to S10-42, three edge cases, the second "Done when" line
- **Needs first**: [10a](#part-10a-focus-sessions-notes-cards-and-reviews), [10b](#part-10b-exam-plans), [08b](08-chat.plan.md#part-08b-chat-that-explains-fast-and-safe), [02a](02-course-knowledge.plan.md#part-02a-reading-documents)
- **Part 9 proofs**: none are assigned to Section 10. The AI boundary of 02a is used as it is.

### What Section 0 decides
| Result | What changes here |
|---|---|
| 0C: practice questions were poor (under 4 of 5) | Build Tasks 1, 2 and 5 first and judge one deck before the screens |
| 0C: only a cloud model passed | Slides would leave the PC. Ask again for this use, naming it. Until then this plan waits. |
| 0B under 4 | Only lectures whose slides the student confirmed by hand |

### UX Design
```
BIO, LECTURE 9: MEMBRANES                          PRACTICE   3 of 10
 [Summary] [Key terms] [Practice]                   How many sodium ions does the pump
 Written by the AI from these slides.               move out for each ATP?
 It can be wrong.                                     ( ) 1    (o) 3    ( ) 4    ( ) 5
  - The membrane is a phospholipid                  Right. "moves 3 Na+ out and 2 K+ in
    bilayer.                      [Slide 4]          for each ATP"                [Slide 5]
  - Ions need a protein to cross. [Slide 4]         [Next]                  [This is wrong]
 Slides 3 and 8 are pictures and were not read.
SETTINGS, AI                                        BIO, COURSE PAGE
 Practice questions   on   47 of 50 were good        AI study tools   [On] [Off]
 Summaries            off  not judged yet [Judge]    Your syllabus: "Use of AI tools is not
 Marked wrong since:  3 of 84                         permitted on graded work."   p. 6
```
| Touchpoint | Behavior |
|---|---|
| Before the gate is passed | The three parts (terms, summary, questions) don't exist. Only Settings speaks of them. |
| Too little text | "These slides are mostly pictures or headings. There isn't enough text to make questions from." [Make a card yourself] |
| Switched off for a course | These parts are gone, and "AI study tools are off for this course. [Change]" stands on the course page |
| [Slide 5] | Opens that slide beside the question, drawn by 06a |

### Mandatory Reading
[Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents): AI_BOUNDARY, UNTRUSTED_TEXT_PATTERN, Tasks 3, 6. [Part 08b](08-chat.plan.md#part-08b-chat-that-explains-fast-and-safe): WRITTEN_TEXT, Tasks 2, 3, 5. [Part 06a](06-materials-and-lectures.plan.md#part-06a-the-library): LIBRARY_CONTRACT. [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides): LECTURE_VIEW. [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), Task 3. [Part 10a](#part-10a-focus-sessions-notes-cards-and-reviews): STUDY_ITEM, REVIEW_SCHEDULE. [Part 10b](#part-10b-exam-plans): EXAM_PLAN.

### External Documentation
Checked 2026-12-26.

| Topic | Source | Key takeaway |
|---|---|---|
| Forms | [Ollama, structured outputs](https://docs.ollama.com/capabilities/structured-outputs) | The schema goes into `format` and also into the prompt, temperature 0. The page doesn't say whether `max_items` is obeyed, so code cuts long lists (**unverified**). |
| Quizzing | [IES practice guide](https://ies.ed.gov/ncee/WWC/Docs/PracticeGuide/20072004.pdf) | See 10a |

No new library. Whether the chosen model can meet the gate is **not known**. 0C looks at only five questions.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: MIGRATION_PATTERN, JOB_PATTERN, ACTIVITY_PATTERN, TEST_STRUCTURE (01a), AI_BOUNDARY, UNTRUSTED_TEXT_PATTERN (02a), QUESTION_CONTRACT (02b), CHAT_REGISTRY (08a), WRITTEN_TEXT (08b), STUDY_ITEM (10a). This plan adds two, also **planned, not yet real code**.

#### STUDY_HELP
```sql
ALTER TABLE study_item ADD COLUMN choices TEXT;      -- JSON list, shuffled once. null: no choices, the student says "knew it"
ALTER TABLE study_item ADD COLUMN quote TEXT;        -- the words on the slide
ALTER TABLE study_item ADD COLUMN made_with TEXT;    -- model id and a hash of our instructions and form
CREATE TABLE course_study (                          -- no row: AI on, questions on
  owner_id TEXT NOT NULL REFERENCES owner(id), course_id TEXT NOT NULL,
  ai_mode TEXT NOT NULL,                             -- on | off | unanswered (counts as off)
  wants_questions INTEGER NOT NULL,                  -- 0 for courses where slide quizzes don't fit
  taking_quiz_until TEXT, not_taking_until TEXT,     -- Task 1
  PRIMARY KEY (owner_id, course_id), FOREIGN KEY (owner_id, course_id) REFERENCES course(owner_id, id)) STRICT;
CREATE TABLE study_made (                            -- one row for each lecture and kind: the work list, and the summary
  owner_id TEXT NOT NULL REFERENCES owner(id), meeting_id TEXT NOT NULL,
  kind TEXT NOT NULL,                                -- terms | summary | questions
  state TEXT NOT NULL,                               -- waiting | done | too_little_text | nothing_good | failed
  source_hash TEXT NOT NULL,                         -- of the text and slide range it was made from
  points TEXT,                                       -- summary only: JSON [{ text, quote, material_id, page, is_wrong }]
  made_with TEXT, tries INTEGER NOT NULL, updated_at TEXT NOT NULL,
  PRIMARY KEY (owner_id, meeting_id, kind)) STRICT;
CREATE TABLE study_judgement (
  owner_id TEXT NOT NULL REFERENCES owner(id), id TEXT NOT NULL, made_with TEXT NOT NULL, kind TEXT NOT NULL,
  meeting_id TEXT NOT NULL, shown TEXT NOT NULL, is_right INTEGER, is_on_slide INTEGER, judged_at TEXT,
  PRIMARY KEY (owner_id, id)) STRICT;
```
```rust
// crates/engine/src/study/may_help.rs - asked before every AI study job and every showing of its results. No other place decides this.
pub enum HelpAnswer { Allowed, NotAllowed { why: NoHelp, text: String } }      // AiOff | NotAnswered | ExamNow | TakingQuiz | AskQuiz
pub fn may_help(db: &OwnerDb, course_id: Option<&Id>, now: Timestamp) -> Result<HelpAnswer>;
// crates/engine/src/study/quality_gate.rs
pub enum HelpKind { Questions, Terms, Summary, Explain }
pub fn is_gate_open(db: &OwnerDb, kind: HelpKind, made_with: &str) -> Result<bool>;
```

#### CHECKED_OUTPUT
```rust
// crates/rules/src/study/check_study_output.rs - pure. What the AI wrote, against the slides. The only way into study_item and study_made.
pub struct SlideText { pub material_id: Id, pub number: u32, pub text: String }
pub enum Refused { QuoteNotOnSlide, AnswerNotOnSlide, GivesAnswerAway, PointsOutside, Notation, TooLong, Link, Duplicate }
pub fn check_question(q: &RawQuestion, slides: &[SlideText], known: &[KnownQuestion]) -> Result<CheckedQuestion, Refused>;   // { question, answer }
pub fn check_term(t: &RawTerm, slides: &[SlideText]) -> Result<CheckedTerm, Refused>;       // { term, quote, page }
pub fn check_point(p: &RawPoint, slides: &[SlideText]) -> Result<CheckedPoint, Refused>;    // { point, quote, page }
```

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/migrations/0019-ai-study.sql` | CREATE | STUDY_HELP |
| `crates/rules/src/study/`: `check_study_output.rs`, `study_forms.rs`, `slide_chunks.rs`, `pick_test.rs`, `ai_rule_words.rs` | CREATE | Pure rules |
| `crates/engine/src/study/`: `may_help.rs`, `quality_gate.rs`, `study_job.rs`, `study_help.rs`, `explain_slide.rs`; `study_items.rs`, `reviews.rs`, `routes.rs`; `crates/engine/src/materials/meaning.rs`, if 06a's Task 8 was built | CREATE; UPDATE | Behavior; what the switch and a live quiz leave out |
| `crates/engine/src/chat/questions/explain.rs`, `practice.rs` | UPDATE, CREATE | The switch, "quiz me" |
| `crates/engine/src/app.rs`, `crates/engine/src/knowledge/questions.rs` | UPDATE | Wiring, kind `ai_rule` |
| `src/web/study/`: `LectureHelp.tsx`, `PracticePage.tsx`, `TestPage.tsx`, `ExplainSlide.tsx`; `src/web/settings/JudgeStudyHelp.tsx`, `src/web/course/AiSwitch.tsx`; `src/web/attendance/CatchUpPart.tsx` | CREATE; UPDATE | Screens |
| `tests/rules/study/`, `tests/engine/study/`, `tests/fixtures/chat/requests.rs`, `tests/e2e/section-10c.spec.ts` | CREATE; UPDATE | Proofs |

### NOT Building
- Solving, writing or checking anything that is handed in (PRD).
- A second AI that judges the first. It would share its mistakes. Code and the student judge.
- Reading pictures on slides. Difficulty levels, open questions graded by the AI, chat about a question.
- A cloud model. Questions from readings, videos or websites: only confirmed slides and the student's own notes files.
- Practice results as grades. They never reach `list_scores` (09a).

### Step-by-Step Tasks

#### 10c, Task 1: The switch, and live quizzes (S10-40, S10-41)
- **ACTION**: Write migration `0019`, `ai_rule_words.rs`, `may_help.rs`, `AiSwitch.tsx`, the question `ai_rule`.
- **MIRROR**: QUESTION_CONTRACT
- **IMPLEMENT**, `may_help`, the first row that fits:

| # | Situation | Answer |
|---|---|---|
| 1 | The course is `off` | "AI study tools are off for this course." |
| 2 | `unanswered` | The question `ai_rule`, with its quote |
| 3 | An exam of the course is on now (`exam_slot`), or it is a window (take-home) that is open and not handed in | "Your Bio midterm is on until 11:50. This opens again after it." |
| 4 | `taking_quiz_until` is in the future | "Closed until 4:30 pm, because you're taking Quiz 4." |
| 5 | A quiz of the course is open in Canvas now (`opens_at` to `closes_at`, or due today without them), not handed in (or handed in, but more than one attempt is allowed or the number is not known), and `not_taking_until` has passed | "Quiz 4 is open until Thu 11:59 pm. Are you taking it now?" [No] (asks again after 1 hour) [Yes] (closed for its time limit, or 2 hours) |
| 6 | Otherwise | allowed |

  Without a course (chat's "explain it without my files"), rows 3 and 4 count for every course. In rows 3 and 4 the reviews leave out cards written by hand as well.
- **IMPLEMENT**, what the switch covers: making and **showing** terms, summaries, questions, explain slide, the three quick questions, the mixed test, reviews of AI items, and chat's `explain`: its files of that course are not searched. Search by meaning (06a, Task 8) leaves the course out too, since a model does it; search by words stays. Items made by the AI are hidden, not deleted, and are not in an export of cards. Cards written by hand stay. Reading syllabi and announcements goes on: that is organizing, not studying. The page says so.
- **IMPLEMENT**, `ai_rule_words.rs`: the words "AI", "A.I.", "artificial intelligence", "generative", "ChatGPT", "Copilot", "Gemini", "Claude", "language model", as whole words ("AI" only in capitals), in the text of the syllabus and in `policy` entries. Found: `unanswered`, and the question "Your Bio syllabus mentions AI. May you use AI study tools?" with the sentence and page. [Yes, for studying] [No] Nothing found: on, and the course page says "The syllabus doesn't mention AI. Ask if you're not sure." The app never decides what the sentence means. A new syllabus with another sentence asks again.
- **What the app can't know**: whether a quiz was started, an exam it never heard of, a quiz on another website. This stands in Settings in these words. It never opens a quiz by itself (10a, Task 2) and never reads quiz questions: files that match an open quiz or assignment are no source (Task 2).
- **GOTCHA**: `may_help` is asked when showing too, not only when making. Otherwise yesterday's summary would be open during the exam. Reviews already leave out a course while its exam is on (10a, Task 5).
- **VALIDATE**: each row; two courses; a take-home exam open for 3 days, handed in on day 2 (opens again); the word "aid", "said", "AI-generated"; the switch turned off while a job runs (its result is thrown away); every route of this plan is called for a course that is off (a test that reads the route list).

#### 10c, Task 2: From slides to text (S10-20, "too little text")
- **ACTION**: Build `slide_chunks.rs` and the source rules in `study_help.rs`.
- **IMPLEMENT**, sources of a lecture: files with status `confirmed` and their slide range (06b), and the student's own files for it. Never a `likely` one. Never a file whose name matches an open assignment, quiz or exam (08b's rule for `choose_pages`), nor a practice exam (10b).
- **IMPLEMENT**, a slide is usable if it isn't a picture and has at least 8 words and 40 letters. Fewer than 3 usable slides, or 600 letters in all: `too_little_text`, no AI call at all. At most one question for every two usable slides, and 10 for a lecture.
- **IMPLEMENT**: `[slide 14]` before each slide, whole slides together up to 6,000 letters for each call (about 2,000 tokens, 08b). A longer slide is cut at a line, and is then not used for questions.
- **IMPLEMENT**, courses where this doesn't fit: a title with writing, composition, rhetoric, programming, coding, studio, workshop, or the name of a language: `wants_questions` starts as 0. "Questions from slides rarely fit a course like this. [Make them anyway]" Terms and summaries stay.
- **VALIDATE**: pictures only; headings only; exactly 3 slides; 90 slides; one slide of 9,000 letters; a range inside a big file; the answer sheet of an open problem set (not used).

#### 10c, Task 3: What the AI writes, and what code lets through (S10-10, S10-11, S10-20)
- **ACTION**: Build `study_forms.rs` and `check_study_output.rs`.
- **MIRROR**: CHECKED_OUTPUT, AI_BOUNDARY, UNTRUSTED_TEXT_PATTERN
- **IMPLEMENT**, three forms, each through `fill_form`, `answer_tokens` 1,500:

| Kind | Form, a list of | At most | What is shown |
|---|---|---|---|
| Terms | `term`, `quote`, `page` | 12 a lecture | The term, and the **slide's own text** at the place of the quote. None of the AI's words. |
| Summary | `point` (up to 160 letters), `quote`, `page` | 8 a lecture, 4 a call | The point, and its slide |
| Questions | `question`, `answer`, `wrong` (3), `quote`, `page` | 5 a call | Below |

  Summaries use a form too, not `write_text` as 08b noted. Each point needs its slide, and only a quote proves it.
- **IMPLEMENT**, the choices are the answer and the three wrong ones, shuffled by code. So the answer is always among them. The AI never says which letter is right.
- **IMPLEMENT**, `check_question`, in this order:

| # | Check | Otherwise |
|---|---|---|
| 1 | Question up to 200 letters, answer up to 120, no web address | `too_long`, `link` |
| 2 | `to_plain_notation` (10a) understands all formulas | `notation` |
| 3 | No "this slide", "the figure", "above", "the professor", "all of the above" | `points_outside` |
| 4 | `locate_quote` (02a) finds the quote. The page is the one **found**, not the one the AI named. | `quote_not_on_slide` |
| 5 | Every number of the answer stands on that slide as a whole number, and at least two thirds of its longer words do ("phospholipids" fits "phospholipid": the first 5 letters) | `answer_not_on_slide` |
| 6 | The answer isn't inside the question | `gives_answer_away` |
| 7 | Not the same as a question of this lecture, **including those marked wrong**: 70% of the longer words in common, or the same answer and 40% | `duplicate` |

  Then the choices: all different, none empty, and no wrong one inside the quote ("2 K+ in" would make "2" half right). If this fails the question stays, without choices: [Show the answer], [Missed it], [Knew it].
- `check_point` uses 1 to 5 for the point. `check_term`: the quote is found, and the term stands in it or in the line above it.
- **Tried** with a throwaway JavaScript version on 16 made-up questions: all 16 came out as meant. **One wrong question got through, as expected**: "Water moves away from the higher concentration", where the slide says "toward". All its words are on the slide. Code can't see this. That is what the gate and "This is wrong" are for.
- **GOTCHA**: slide text often loses raised and lowered digits ("H2O", "x2"). The quote must match the text as read, and the slide itself shows the real formula.
- **GOTCHA**: planted text in a slide can only fill the form. At worst it is a silly question.
- **VALIDATE**: the 16 cases and one for each `Refused`; terms and points; a deck with planted instructions; the notation table of 10a.

#### 10c, Task 4: In the background (S10-20, "without blocking")
- **ACTION**: Build `study_job.rs`; react to `materials`.
- **MIRROR**: JOB_PATTERN, `reading_job.rs` (02c)
- **IMPLEMENT**: a row `waiting` for each kind whose gate is open, for the lectures of decision 3. The job is due when a row waits, `is_background_reading_on`, **no document waits to be read** (02c), and chat holds nothing (08b). One call for each run, `priority: "background"`. So chat and syllabi always go first, and chat stops a running call. Order: lectures of the nearest exam, then the newest class.
- **IMPLEMENT**: [Make them now] on the lecture page uses `"now"`. The page shows "Making questions. You can go on studying."
- **IMPLEMENT**: 3 tries for `failed`, an hour apart. "waiting" (AI not running) is not a try. Fewer than 2 good questions of a lecture: `nothing_good`, "No good questions came out of these slides."
- **IMPLEMENT**, slides were replaced, or the range or file of a lecture changed (`source_hash`): each AI item is checked again on the new text. Quote found: it stays, with its new slide number and its review dates. Not found: `retired`, not shown, and new ones are made. Edited AI items and hand-made cards always stay, with "The slide has changed" if their quote is gone. The class moved to other slides: the same rule.
- **IMPLEMENT**: the results are saved in one transaction, after asking `may_help` and `source_hash` once more.
- **GOTCHA**: questions don't enter the reviews by themselves. They do after the first answer (10a: 10 new cards a day are too many).
- **VALIDATE**: a syllabus uploaded in the middle; Chat opened in the middle; the PC off in the middle; a new version with one slide more, with one fact changed; the same file under a new name; AI not running for a day. Time for each lecture on this PC goes to `docs/results/10-results.md`.

#### 10c, Task 5: The gate ("9 in 10")
- **ACTION**: Build `quality_gate.rs` and `JudgeStudyHelp.tsx`. Build this **before** the screens of Task 6.
- **IMPLEMENT**, the steps in Settings:
  1. The student picks 5 lectures with enough text, from at least 3 courses. The choice is fixed before anything is made.
  2. The app makes everything for them, with the same code as later. What code refused is counted and not shown.
  3. The student judges every item next to its slide: **[Correct] [Not correct]** and **[The slide answers it] [It doesn't]**. It can be stopped and continued.
  4. The result:

| Kind | Judged | Opens with |
|---|---|---|
| Questions | 10 from each deck, 50 | **45 good on both**. With fewer than 50: at least 40 judged, and 9 in 10. |
| Terms | 5 from each, 25 | 23: it is a real term, and the text explains it |
| Summary points | All, up to 40 | 9 in 10: true, and on the slide |
| Explanations of a slide | 2 slides from each, 10 | 9 |

- Each kind opens for itself. The three quick questions and the mixed test (S10-25, S10-35) belong to questions.
- **IMPLEMENT**: `made_with` is the model's id and a hash of our instructions, form and checks' version. Another model or a changed instruction closes the gate until it is judged again. Items made before stay.
- **IMPLEMENT**, not passed: "41 of 50 were good, 45 are needed." The kind stays off. [Try another model] [Judge again after a change]. All 50 are judged anew: swapping only the bad ones would prove nothing. S10-20 and S10-35 then wait, as the PRD says, and Sections 10a and 10b ship.
- **IMPLEMENT**, afterwards: "Marked wrong: 3 of 84" in Settings. Over 1 in 10 of the last 50 answered: "Judge again?" It closes nothing by itself.
- **GOTCHA**: `npm run score` (02a) still leaves slide decks out. Whether a question is correct can't be compared with a list.
- **By the user**, in `docs/results/10-results.md`: counts for each deck, as Course A to C, without any slide text.
- **VALIDATE**: 44 and 45 of 50; 36 of 40, 35 of 40, 39 judged; model changed; half judged, app restarted; every kind closed at the start, and its routes answer `not_found`.

#### 10c, Task 6: Reading, practicing, throwing out (S10-10 to S10-12, S10-20, S10-21, S10-24, S10-42)
- **ACTION**: Build `LectureHelp.tsx`, `PracticePage.tsx`, `explain_slide.rs`, `ExplainSlide.tsx`.
- **IMPLEMENT**, the label, always above: "Written by the AI from these slides. It can be wrong." Terms: "Picked by the AI. The words are the slide's." After an edit: "Written by the AI, changed by you". Each point, term and question has [Slide 5]. Unread picture slides are named below.
- **IMPLEMENT**, practice: questions of one lecture, never answered ones first. After the answer: right or not, the quote, [Slide]. It counts as an answer in 10a (`answer_item`), which puts it into the reviews: missed, in 3 days.
- **IMPLEMENT**, terms: [Make cards] with a tick on each. They become `term` items, due tomorrow, and can be edited like any card.
- **IMPLEMENT**, [This is wrong] on every AI item, one tap, no question: `state` `wrong`, gone from practice, reviews, tests and export. It is never shown or made again (check 7). Undo is in Activity, because a finger slips.
- **IMPLEMENT**, explain this slide (`write_text`, "now", `answer_tokens` 300): only this slide's text goes in, at most 120 words. [Simpler] [An example] do it again with one more fixed sentence. Label and slide as above. It isn't stored. A picture slide: "This slide is a picture. The app can't read it." An example is the AI's own, so its label says "The example isn't from your slides. Check it."
- **IMPLEMENT**: all texts are shown as plain text through `to_plain_notation`.
- **VALIDATE**: each label; wrong, then made again (stays away); edit, then replaced slides; explain during an exam, for a switched-off course, on a picture; keyboard and axe as in 03b, Task 7; every AI text on screen has its label (a test over all components with `made_by: "ai"`).

#### 10c, Task 7: Three quick ones, and a mixed test (S10-25, S10-35)
- **ACTION**: Build `pick_test.rs`, `TestPage.tsx`; extend `CatchUpPart.tsx`.
- **IMPLEMENT**, after the parts of a catch-up block and before "How did it go?": three items of this lecture, never answered ones first, questions before cards. Fewer: what there is. None: nothing is shown. [Skip] is always there. The PRD's story: one is missed on Monday and is back on Thursday.
- **IMPLEMENT**, `pick_test(topics, items, 20)`, pure: at least one for each topic of the exam that has any, the others by the parts of 10b (weak 3, not rated or okay 2, strong 1), never answered first, then longest ago. The order is mixed by a fixed rule from the test's id, so a reload shows the same test.
- **IMPLEMENT**, the test: no answers until the end. Then by topic: "Energy 1 of 4. [Mark as weak]". Topics without questions are named. Missed ones go into the reviews. It says "Practice. This is not a grade." and offers itself in the mixed review of 10b.
- **VALIDATE**: 8 topics and 5 items; a topic without any; the same id twice; [Mark as weak] changes the words of coming blocks and no times; `list_scores` is unchanged after a test.

#### 10c, Task 8: Chat, and closing checks
- **ACTION**: Update `explain.rs`, register `practice`, write `section-10c.spec.ts`.
- **IMPLEMENT**: the first row of 08b's Task 3 is `may_help`. It is asked again for the course of each page found. A course that is off: "AI study tools are off for Bio." and the pages as plain links, because search is not AI.
- **IMPLEMENT**, the question `practice`: "quiz me on {lecture or course}" gives a link to the practice page, the reviews if there are no questions, or why not. No question is asked inside Chat. Two rows for `requests.rs`: "quiz me on bio lecture 9" (P), "can you test me for the bio midterm" (AI). 44 names, below the 50 at which 08a measures again.
- **IMPLEMENT**, the story: slides are posted, the gate is open, questions are made while a syllabus arrives, a catch-up ends with three, one is missed and returns on Thursday, one is wrong and never returns, slides are replaced, the course is switched off.
- **VALIDATE**: the story; 08a's set again with the model; 08b's planted-text test with this plan's jobs; 09b's test that no score reaches an AI job.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S10-10 summary with slide numbers | 3, 6 | `check_point`, [Slide] on each |
| S10-11 terms with the slide's own words | 3, 6 | Shown text equals the slide's |
| S10-12 (S) explain this slide | 6 | Simpler, example, picture |
| S10-20 questions linked to their slide | 2, 3, 5, 6 | 16 cases, gate |
| S10-21 cards from terms, editable | 6 | [Make cards]. By hand: 10a. |
| S10-24 "This is wrong" for good | 3, 6 | Made again, stays away |
| S10-25 (S) three questions after a catch-up | 7 | Monday to Thursday |
| S10-35 (S) mixed test | 7 | `pick_test` |
| S10-40 switch for each course | 1, 8 | All routes, chat's explain |
| S10-41 never help with a live quiz or exam | 1; 10a, 2 and 5 | Six rows |
| S10-42 label, slide one tap away | 6 | Label test |
| Edge: pictures or only headings | 2 | `too_little_text` |
| Edge: math and chemistry notation | 3; 10a, 4 | `notation` |
| Edge: skills courses | 2 | `wants_questions` |
| Done: 9 in 10 on 5 real decks, by the user | 5 | 45 of 50 |
| PRD part 14: do professors restrict AI? | 1 | `ai_rule` |
| All others | [10a](#part-10a-focus-sessions-notes-cards-and-reviews), [10b](#part-10b-exam-plans) | Trace tables there |

### Validation Commands
As in [part 01a](01-canvas-connection.plan.md#part-01a-foundation): `npm run check`, `npm test`, `npm run build`, `npm run test:e2e`, `npm run audit`. Tests use the scripted model. The gate is judged by hand, with the real one.

`architecture.rs` also fails if a file of `crates/engine/src/study` calls `fill_form` or `write_text` without `may_help`, if SQL outside `crates/engine/src/study` names `course_study` or a `study_` table other than `study_block` (migrations and backup excepted), or if this area uses `scores.rs` or `course_grades.rs`.

### Acceptance Criteria
- [ ] Every trace row passes, and the two-owner tests of 01b cover the new routes
- [ ] The second "Done when" line is ticked with the user's counts, **or** the kinds that failed stay off and the PRD row says so
- [ ] The Section 10 row in `docs/PRD.md` part 6 is updated

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| The local model doesn't reach 9 in 10 | High | Medium | Judged early, each kind for itself, 10a and 10b ship anyway |
| A wrong question is learned by heart | Medium | High | Quote and slide after each answer, one tap to remove |
| A professor forbids AI and the syllabus doesn't say so | Medium | High | The course page says to ask, one switch |
| The student says "not taking it" and is | Low | High | The app can't know. It says so, and never holds quiz content. |
| It keeps the PC busy | Medium | Low | One call at a time, only recent lectures, 02a's switch |

### Notes
- **For Section 11**: the switch is the student's own. A school might want to set it. The gate is for each installation's model, so with one shared model it is judged once by us.
- **Confidence**: 8 out of 10 for the checks and the switch. 5 out of 10 that questions pass with the first model.
