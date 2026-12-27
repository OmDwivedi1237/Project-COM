# Implementation plan: Section 4, Planner

The one plan for this section. It has 2 parts, built in this order. Finish one part, run its checks and commit before starting the next.

| Part | What works after it |
|---|---|
| [04a Making the plan](#part-04a-making-the-plan) | One button puts study blocks into your free time |
| [04b Living with the plan](#part-04b-living-with-the-plan) | The plan adjusts itself, says why, and can be undone |

Inside a part, "this plan" means that part, and "Task 3" means that part's Task 3. A task in another part is written with its label, such as "04a, Task 3".

## Needs the user

### For part 04a
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | How many hours a day can you really study? | 3 on weekdays, 4 on weekend days (PRD part 8) |
| 2 | When do you like to study? | Noon to 9 pm is tried first. Other free hours are used only when needed. Without this, every block would start at 8 am. |
| 3 | How long do your essays usually take? | 1 hour for each 250 words. If no length is known: 4 hours, shown as a guess. |

### For part 04b
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | **Follow the plan for one real week**, and note the minutes spent changing it (Task 9) | Section 4 stays open until it is done |
| 2 | May the app change the plan without asking? | Yes, as PRD part 4 says. One switch makes it ask. |
| 3 | A block nobody answered counts as "not done" 2 hours after it ended | Yes. A later "done" still counts and corrects the plan. |
| 4 | A light day is half the normal limit | Yes |

## Part 04a: Making the plan
### Summary
One pure function turns tasks, estimates, free time and limits into study blocks. The same input always gives the same plan, and what has no room is named, never dropped. This part ends with a [Plan my week] button that fills Today and the calendar. [04b](#part-04b-living-with-the-plan) makes it replan by itself, and adds answers, undo and the choices when it does not fit.

### User Story
As a student, I want my week planned from what is due and when I am free, so that I start studying instead of planning.

### Problem -> Solution
The app knows deadlines and free time but not when to work on what -> blocks with a purpose, a reason and a link, inside limits that are never broken.

### Metadata
- **Complexity**: Large (about 25 small files)
- **Source PRD**: [docs/prd/04-planner.md](../prd/04-planner.md): S4-01 to S4-07, S4-09, S4-10, S4-21, S4-30 (finding it), S4-32
- **Needs first**: [02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), [03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), [03b](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add)
- **Part 9 proofs**: none are assigned to Section 4

### What Section 0 decides
Nothing here. The planner uses no AI and no phone. If hand-in status can't be read (0A), a task stays in the plan until the student says it is done.

### UX Design
```
TODAY                                             CALENDAR, BLOCK PANEL
STUDY   1 h 45 today                              Chem problem set 4, first half            [Close]
 12:00  Chem problem set 4, first half   60 min   Mon Oct 5, 12:00 - 1:00
        Due tomorrow, worth 2%          [Start]   Why: Due tomorrow, worth 2%
  2:00  History reading 3                45 min   Links: Problem set 4 in Canvas
        Due Wednesday                   [Start]   Estimate for the whole task: 2 h  [Change]
                                                           a starting guess for problem sets
NOT IN THE PLAN (1)
 30 min of Chem problem set 5: no room before Wed night
```
| Touchpoint | Behavior |
|---|---|
| Today and Calendar | [Plan my week] until 04b plans by itself. Blocks stand where 03a and 03b left a place for them. |
| Task panel (02b) | New line: "Estimate 2 h, a starting guess. [Change]" and "Planned: Mon 12:00, Mon 2:00" |
| Settings, Studying | Daily limits, preferred time, block length, break, finish target |

### Mandatory Reading
[Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar): TAKEN_TIME, CALENDAR_ITEM, Task 4. [Part 03b](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add): NEXT_THING. [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link): TASK_VIEW, Tasks 3 and 5. [Part 01a](01-canvas-connection.plan.md#part-01a-foundation): all patterns. `docs/prd/04-planner.md`.

### External Documentation
| Topic | Source | Key takeaway |
|---|---|---|
| Start of a day | [`jiff`, `Zoned::start_of_day`](https://docs.rs/jiff/latest/jiff/struct.Zoned.html#method.start_of_day), checked 2026-12-27 | The first moment that exists on that date. Days are never taken to be 24 hours long. |

**No optimisation library.** Placing by deadline, earliest first, already finds room whenever there is room, apart from breaks and minimum lengths. A solver would find slightly fuller weeks, but could not explain a block in one line, and could move everything after a small change.
**No property-test library.** `proptest` would shrink failing weeks to small ones. Our own 40-line generator with a printed seed is enough. It is the fallback if a failing week is ever hard to understand.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: REPOSITORY_PATTERN, SERVICE_AND_ROUTE_PATTERN, ACTIVITY_PATTERN, TEST_STRUCTURE (01a), TASK_VIEW (02b), TAKEN_TIME, CALENDAR_ITEM (03a), NEXT_THING (03b). This plan adds two, also **planned, not yet real code**.

#### MAKE_PLAN
```rust
// crates/rules/src/planner/plan_types.rs. Every moment is a whole number of minutes since 1970 in UTC (i64). No time zone, no clock.
pub struct PlanInput {
    pub now: i64,
    pub days: Vec<PlanDay>,               // today first, 21 days
    pub work: Vec<WorkItem>,
    pub existing: Vec<ExistingBlock>,     // blocks that have not ended. Ended ones are already counted in need and used.
    pub last_short: BTreeMap<String, i64>,   // what the plan before this one could not place
    pub rules: PlanRules,                 // the settings: min_block 25, max_block 90, break_minutes 10
}
pub struct PlanDay {
    pub on: Date, pub from: i64, pub to: i64,        // midnight to midnight in the school's zone
    pub limit: i64, pub used: i64,                   // used: minutes already studied that day
    pub free: Vec<Span>, pub preferred: Option<Span>,   // free never crosses midnight. Span is { from, to }.
}
pub struct WorkItem {
    pub key: String,                      // "task:<id>". Section 7 adds "catchup:<meeting_id>".
    pub need: i64,                        // minutes still to plan, a multiple of 5
    pub earliest: i64,                    // never before this
    pub calm_from: i64,                   // better not before this
    pub target: i64,                      // should be finished by then
    pub deadline: i64,                    // must be finished by then
    pub spread: Spread,                   // Any | EveryDay (exam and quiz study)
    pub weight: f64, pub is_started: bool, pub is_heavy: bool,
}
pub struct ExistingBlock { pub id: Id, pub work_key: String, pub from: i64, pub minutes: i64, pub is_pinned: bool }
pub struct PlanOutput {
    pub blocks: Vec<PlannedBlock>,        // { id: Option<Id>, work_key, from, minutes, is_pinned, why }
    pub short: Vec<Short>,                // { work_key, minutes, tight_on }: what does not fit
    pub pinned_problems: Vec<PinnedProblem>,   // { block_id, problem: Taken | AfterDeadline }
}
pub enum Why { Kept, Calm, Earlier, LastDay }
// crates/rules/src/planner/make_plan.rs
pub fn make_plan(input: &PlanInput) -> PlanOutput;
```

#### STUDY_BLOCK
```sql
CREATE TABLE study_block (
  owner_id TEXT NOT NULL REFERENCES owner(id), id TEXT NOT NULL,
  work_key TEXT NOT NULL, task_id TEXT, course_id TEXT,   -- task_id is null for work that is not a task
  starts_at TEXT NOT NULL, ends_at TEXT NOT NULL,
  purpose TEXT NOT NULL,              -- "Problem set 4, first half". Rewritten until the block has ended.
  reason TEXT NOT NULL,               -- calm | earlier | last_day | moved | extra | by_you. Words are made when shown.
  is_pinned INTEGER NOT NULL, was_moved INTEGER NOT NULL,
  started_at TEXT, outcome TEXT,      -- null | done | more_time | not_done | no_answer
  actual_minutes INTEGER, answered_at TEXT, is_settled INTEGER NOT NULL,   -- the last one is for 04b, Task 4
  removed_at TEXT, created_at TEXT NOT NULL,
  PRIMARY KEY (owner_id, id),
  FOREIGN KEY (owner_id, task_id) REFERENCES task(owner_id, id),
  FOREIGN KEY (owner_id, course_id) REFERENCES course(owner_id, id)
) STRICT;
```
```rust
// crates/engine/src/planner/blocks.rs - how every other section reads blocks. Nobody else queries study_block.
pub fn list_blocks(db: &OwnerDb, range: &TimeRange, now: Timestamp) -> Result<Vec<StudyBlockView>>;
pub struct StudyBlockView {
    pub block: BlockView,                                          // 03b, flat in JSON
    pub work_key: String, pub minutes: u32, pub purpose: String, pub reason_text: String, pub links: Vec<LabeledLink>,
    pub started_at: Option<Timestamp>, pub is_pinned: bool, pub outcome: Option<Outcome>, pub can_answer: bool,
}                                                                  // Outcome: Done | MoreTime | NotDone | NoAnswer
pub fn start_block(db: &OwnerDb, id: &Id, now: Timestamp) -> Result<()>;    // a second call changes nothing
pub fn read_short(db: &OwnerDb) -> Result<Vec<ShortView>>;                  // { title, work_key, minutes, tight_on }
```
A block that moves keeps its `id`, so Section 5 can replace its message. Removed blocks keep their row with `removed_at`, and are never listed.

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/migrations/0007-planner.sql` | CREATE | `study_block`, `day_limit`, `plan_run` |
| `crates/rules/src/planner/`: `plan_types.rs`, `make_plan.rs`, `place_work.rs`, `openings.rs`, `share_out.rs`, `starting_estimate.rs`, `work_item.rs`, `describe_block.rs` | CREATE | Pure rules |
| `crates/engine/src/planner/`: `estimates.rs`, `collect_work.rs`, `build_input.rs`, `save_plan.rs`, `blocks.rs`, `routes.rs` | CREATE | In and out of the function |
| `crates/rules/src/knowledge/field_schemas.rs`, `crates/engine/src/knowledge/tasks.rs`; `crates/rules/src/knowledge/read_word_count.rs` | UPDATE; CREATE | Fields `estimate_minutes`, `work_done`; `TaskView` gets `estimate_minutes`, `is_work_done`, `word_count` |
| `crates/engine/src/core/settings.rs`, `crates/engine/src/calendar/today.rs`, `list_calendar.rs` | UPDATE | Settings; real blocks instead of `[]`; `study_block` items |
| `src/web/planner/`: `BlockRow.tsx`, `BlockPanel.tsx`, `NotInPlan.tsx`; `src/web/settings/Studying.tsx`; `src/web/course/TaskPanel.tsx` | CREATE; UPDATE | Screens |
| `tests/support/random_week.rs`, `tests/rules/planner/plan_properties.rs` | CREATE | Generated weeks |

### NOT Building
- Everything in 04b: replanning by itself, answers, undo, sick days, choices, learning, project steps.
- Catch-up blocks (7), course at risk (9), exam topics and reviews (10). The Notes say where each will fit.
- Travel time, energy levels, different limits for each course, a block across midnight, dragging blocks.

### Step-by-Step Tasks

#### 04a, Task 1: Tables, settings and two new fields
- **ACTION**: Write migration `0007`, the settings, and the additions to `TaskView`.
- **MIRROR**: MIGRATION_PATTERN, STUDY_BLOCK, FACT_MODEL (02b)
- **IMPLEMENT**: `day_limit`: `on` (key), `kind` (`sick`, `away`, `light`, `extra`, `raised`), `limit_minutes`. `plan_run`: `id`, `made_at`, `because`, `activity_ids`, `input_hash`, `before` (the future blocks it replaced), `changes` (what it did to each block, 04b's `PlanChange`), `short`, `state` (`applied`, `proposed`, `undone`), the lists as JSON.
- **IMPLEMENT**, settings, all announcing `settings` (03a, CHANGE_SIGNAL): `study_limits` `{ weekday: 180, weekend: 240 }`; `preferred_study_time` `{ from: "12:00", to: "21:00" }` or null; `study_blocks` `{ min_minutes: 25, max_minutes: 90, break_minutes: 10 }`; `finish_early_hours` 24. All are multiples of 5 minutes, and the longest block is at least twice the shortest, or splitting breaks.
- **IMPLEMENT**: an estimate the student changes is `set_user_value` with field `estimate_minutes`. So undo, joining two tasks, and "the student's value wins" already work. `work_done` means "nothing left to study or write", and says nothing about handing in.
- **IMPLEMENT**: `read_word_count(text)`, pure: "1,500 words", "500-750 words" (the larger), "at least 1000 words". Nothing else. From the assignment's own description.
- **VALIDATE**: settings limits; the estimate survives a sync and a join; five texts for the word count, one without any.

#### 04a, Task 2: How long will it take? (S4-10)
- **ACTION**: Build `starting_estimate.rs` and `estimates.rs`.
- **IMPLEMENT**: `estimate_for(task)` returns `{ minutes, from, words }`. First that exists: the student's value (`you`), the learned value (`learned`, 04b), the starting value (`guess`). Always rounded up to 5 minutes.

| Task | Starting value |
|---|---|
| Reading | 3 minutes times `page_count`, or 45 |
| Assignment | 120 |
| Project, essay, paper | 60 for each 250 words of `word_count`, or 240 |
| Discussion | 45, replies included |
| Quiz | 60 |
| Exam; exam whose `title_parts` number is `final` | 360; 600 |
| Other | 30 |
| Participation | none, never planned |

- **IMPLEMENT**, parts of one task: child tasks without a value of their own share the parent's estimate equally with it. Children with their own value are taken off the parent's first. So a discussion with a separate reply deadline is 25 and 25, not 45 twice.
- **VALIDATE**: a row for each line; 19 pages (57, so 60); 1,000 words (240); a child with and without its own value; the student's value beats all.

#### 04a, Task 3: From tasks to work items (S4-03, S4-04)
- **ACTION**: Build `work_item.rs` (pure) and `collect_work.rs` with `collect_work(db, now): WorkItem[]`.
- **IMPLEMENT**: a task becomes a work item when it is in a followed course, is not hidden, removed, handed in, excused, done or participation, has a planning date that has not passed, and that date is within 21 days or it already has a future block. A task without a date can't be planned. Coverage (02c) already asks for the date.
- **IMPLEMENT**, `need` = estimate, minus time already spent, minus time waiting for an answer (04b, Task 4). Above zero but under 25 it becomes 25. Time spent is `actual_minutes` of answered blocks, tasks joined into this one included (`joined_task_ids`).
- **IMPLEMENT**, the four moments. "Start of" is midnight on the school's clock:

| | Work to hand in | Exam and quiz study |
|---|---|---|
| `deadline` | `planning_due_at` | The start given by `exam_slot` (03a, Task 4, used for quizzes too). A window: `planning_due_at`. Time not known: the start of that day. |
| `target` | `finish_early_hours` before the deadline | The start of the exam's day |
| `calm_from` | Start of the day 7 days before `target`, or 14 when `need` is over 300 | Start of the day 3 (quiz), 5 (exam) or 10 (final) days before the exam's day |
| `earliest` | `opens_at`, if there is one | 0 |
| `spread` | `any` | `every_day` |

- **IMPLEMENT**, `weight` decides who gets time when there is not enough. First that exists: the task's own `weight_percent`; its weight group (same `title_parts` group) divided by its `count`, or by the number of its tasks if there is no count; a stand-in by type: exam 15, project 10, assignment and quiz 3, others 1. A child has its parent's. A stand-in is never shown to the student.
- **IMPLEMENT**: `is_started` is "some time was spent". `is_heavy` is `need` of 60 or more, for any type but reading and discussion.
- **VALIDATE**: a table test with one task per type; an exam at 11:00, in a window, and with no time; a conflict (the earlier date); no weight anywhere; an item that opens after its target (only the last day is left).

#### 04a, Task 4: Placing the work (S4-01 to S4-04, S4-07, S4-09)
- **ACTION**: Build `openings.rs` and `place_work.rs`, pure. This task covers a plan from nothing in which everything fits.
- **MIRROR**: MAKE_PLAN
- **IMPLEMENT**, words used below:
  - **First moment**: `now` rounded up to 5, plus 15 minutes. New blocks never start before it, nor before the item's `earliest`.
  - **Opening**: a stretch of free time that keeps the break to every block already placed.
  - **Room** of a day for a range: the smallest of: limit minus used minus planned; the longest opening inside the range; 90. Rounded down to 5.
- **IMPLEMENT**, the order of items: `deadline`, then higher `weight`, then started before not started, then `key`. Compare text with `<`, never with `locale_compare`, which depends on the PC's language.
- **IMPLEMENT**, a piece. `left` is what the item still needs, `wish` is the length we want:
```
left under 50: all of it, or no piece here       (two parts of 25 are not possible)
length = the smaller of wish and left
would leave 1 to 24 minutes? length = left if left is at most 90, otherwise left - 25
longer than the room? length = room; if that leaves 1 to 24, length = left - 25
under 25, or longer than the room: no piece here
```
- **IMPLEMENT**, each item in order. `left` = `need` minus its blocks that already stand. Under 25 with blocks standing: make its last movable block longer if that keeps every rule, otherwise it is short by that. `wish` = `left` divided by the number of 90-minute blocks it needs, rounded up to 5, worked out again before each piece:

| Step | Days and range | Which day gets the next piece |
|---|---|---|
| a. Every day (exam, quiz) | `calm_from` to `target`, **not today**, only days with room of 25 or more | Each day in turn, up to its share: `need` divided by the number of these days, rounded up to 5, at least 25. A share over 90 is split. |
| b. Calm | The same range, for what is left and for all other work | The day with the smallest part of its limit planned (compare `planned x other limit`, no fractions). Equal: the earlier day. Days that can hold the whole wish go first. |
| c. Earlier | First moment to `target`, today included | The earliest day with a piece |
| d. Last day | First moment to `deadline` | The earliest day with a piece |
| e. Rest | `left` is under 50 and found no place as a whole | The first day with room of 25: as much as fits |

- What is then left is **short**.
- **IMPLEMENT**, the time in a day. Of all 5-minute marks where the piece fits: inside the preferred time first; then, for heavy work, at least 60 minutes from other heavy blocks; then the earliest.
- **How this follows the PRD's order**: "late if it does not start now" is steps c and d: such an item skips the calm range and starts today. "How soon" is the sort. "How much is it worth" also decides who goes short (Task 5). "Started" breaks ties.
- **Why today is not calm**: a new item due next week should not appear 15 minutes from now, and time freed today stays free.
- **GOTCHA**: `make_plan.rs` may not use a clock, random numbers, or `HashMap` and `HashSet`, whose order changes from run to run: `BTreeMap` or a sorted `Vec` instead. `architecture.rs` checks it for all of `crates/rules`. Weights are compared with `total_cmp`, then by key, so equal ones never depend on chance.
- **VALIDATE**: example 1 below, and a table test for pieces: 120 (60, 60), 100 (50, 50), 95 (50, 45), 40 with room 30 (none, then step e gives 30), 60 with room 40 (35, then 25).

##### Example 1: a normal week, everything fits
Sunday Oct 4 2026, 6 pm. Bio Mon and Wed 10:00 to 11:15. Stats Tue and Thu 11:00 to 12:15. Work Tue and Thu 4 to 7 pm. Limits 180 and 240, quiet 10 pm to 8 am, preferred noon to 9 pm.

| Item, in order | Need | Calm range | Placed |
|---|---|---|---|
| Chem problem set 4, due Tue 11:59 pm | 120 | up to Mon 11:59 pm | Only Monday is left. 60 + 60: Mon 12:00, and Mon 2:00 because heavy blocks stay 60 minutes apart |
| History reading 3, due Wed 11:59 pm | 45 | up to Tue 11:59 pm | Monday has 120 of 180, Tuesday 0. Tue 12:15, after Stats |
| Lab report, due Fri 11:59 pm | 120 | up to Thu 11:59 pm | 60 on Wed (0 planned, earlier than Thu): Wed 12:00. Then Thu (0): Thu 12:15 |
| Stats midterm, Mon Oct 12, 11:00 | 360 | Wed Oct 7 to Sun Oct 11 | 5 days, share 75: Wed 2:00, Thu 2:15, Fri 12:00, Sat 12:00, and the last 60 on Sun 12:00 |

Check: 120 + 45 + 120 + 360 = 645. By day: Mon 120, Tue 45, Wed 135, Thu 135, Fri 75, Sat 75, Sun 60, which is 645. No day is over its limit.

#### 04a, Task 5: Keeping blocks, and when there is not enough room (S4-21, S4-30, S4-32)
- **ACTION**: Build `make_plan.rs` and `share_out.rs`, which put Task 4 to use.
- **IMPLEMENT**, `make_plan`, in this order:

**Step 1, keep what can stay.** Go through `existing`: pinned first, then **frozen** (running, or starting within 180 minutes), then the rest, each by start.
- Its item is no longer in `work`: it has become pointless and goes, pinned or not.
- Pinned: it stays. If its time is taken or it ends after the deadline, it is listed in `pinned_problems`.
- Any other stays when all of these hold: inside free time, not before `earliest`, ends by the deadline, the day's limit holds, and the break to those already kept holds. Frozen ones too: a class moved onto a block always wins.
- An item with more kept than it needs: from its last movable block backwards, remove or shorten (never under 25). The time stays free.

**Step 2, place what is missing** around them, with Task 4. Nothing short of 25 minutes or more: finished.

**Step 3, does last time's answer still hold?** If no block had to go in step 1, and every item is short by no more than in `last_short`, go to step 6. Otherwise a week that does not fit would be shuffled after every small change.

**Step 4, move others only if it helps.** Take the first item that is short by 25 or more. Try its hindrances one at a time: movable blocks that start before its deadline and belong to items later in the order; latest item first, then latest block. Take the block away and do step 2 again. If the total short time falls by 25 minutes or more, it stays away and step 4 starts over. Otherwise it is put back.

**Step 5, share out by weight.** Still short: only pinned and frozen blocks stand now. Take the items by `weight`, highest first, ties in the usual order. Give each its full need, with its own old blocks where they still fit beside those before it. Place everything given out so far with step 2, and again without its old blocks if that was short. Whatever is short in total is taken off **this** item, not off the ones before it. A given amount is 0 or at least 25.

**Step 6, leave no gap.** By weight again: fill openings of 25 minutes or more before the deadline of an item that is short. If a lighter item still has a movable block before that deadline, the heavier item takes over its time, lightest first, then latest block. Repeat until nothing changes. **This is the rule "a 0.5% task never pushes out exam study."**

**Step 7, tidy.** Within one item, blocks that went and blocks that came are paired in order of time, so a moved block keeps its id. Sort by start.

**Step 8, better or nothing.** Only when something is still short by 25 minutes or more, and step 1 took nothing away and shortened nothing. Compare the new plan with simply keeping the old blocks: go through the items by `weight`, highest first, ties in the usual order. The first item whose short time differs by 25 minutes or more decides. It is shorter by less now: take the new plan. Otherwise, or if no item differs that much: keep the old blocks. Without this step, planning an overfull week again with nothing changed moved blocks in about 5 of 20,000 weeks.

- **IMPLEMENT**, `tight_on`, for naming the problem: go through the deadlines in order. The first one where the needs due by then are more than the room up to then is overloaded. A short item belongs to the first overloaded deadline on or after its own, or to its own day.
- **GOTCHA**: less than 25 minutes short is shown on the task ("10 minutes not planned"), and asks nothing.
- **GOTCHA**: a kept block inside the last 24 hours is not moved for comfort. The target is for new blocks.
- **VALIDATE**: examples 2 and 3, and every edge case of the table in Task 6.

##### Example 2: it does not fit
Monday Oct 5, 8:00 am. Same classes, work and times. Monday is a light day (90). All due Wednesday 11:59 pm: history essay 300 (worth 10%), chem problem set 5 180 (2%), online stats quiz 60 (1%).

Room: Mon 90 + Tue 180 + Wed 180 = 450. Need: 540. **90 minutes too much.** Step 5:

| Item, by weight | Given | Placed |
|---|---|---|
| Essay, 300 | 300 | Tue (calm): 75 at 12:15, 75 at 2:30, and 30 at 7:00 pm after work, now full. Mon (earlier): 60 at 12:00, 30 at 2:00, now full. Wed (last day): 30 at 12:00. |
| Problem set, 180 | 180 is short by 30, so 150 | Mon and Tue are full. Wed has 150 left: 75 at 1:30, 75 at 3:45. |
| Quiz, 60 | short by 60, so 0 | - |

Result: problem set short by 30, quiz by 60. Together 90, as counted above. Step 6 finds no opening, since every day is at its limit, and no lighter block to take. `tight_on` is Wednesday.

##### Example 3: one deadline moves
Example 1 is the plan. The lab report is now due **Wednesday** 11:59 pm. Its Thursday block ends after that, so it goes. Its Wednesday block (12:00) stays: it is before the deadline. 60 are missing. The calm range ends Tuesday night, Monday has 120 of 180, Tuesday 45: Tue 1:10 pm, ten minutes after the reading. **One block moved. The other nine did not.**

#### 04a, Task 6: Thousands of generated weeks (Done when)
- **ACTION**: Write `random_week.rs` and `plan_properties.rs`.
- **IMPLEMENT**: a seeded generator (a small one of our own; the seed is printed when a test fails): 21 days, one of 23 hours and one of 25; 0 to 4 taken times a day, some days with no free time; limits 0, 90, 180, 240; light to three times overfull; all types; `earliest` for one in five; with and without a preferred time; `now` at any minute. Then a second plan from the first one's blocks, with one in ten pinned and one deadline moved by 1 to 3 days.
- **IMPLEMENT**, what must hold for every week, first plan and second:

| # | Rule | From |
|---|---|---|
| 1 | No block that is not pinned overlaps a class, exam, busy time, personal event or quiet hours | Done, S4-01 |
| 2 | On a day with such a block, all blocks and time already used stay within the limit | Done, S4-02 |
| 3 | None ends after its deadline, starts before `earliest`, or is newly placed in the past | Done |
| 4 | Blocks last 25 to 90 minutes in steps of 5, with 10 minutes between them | PRD part 8 |
| 5 | For each item, planned plus short is at least its need. Nothing gets lost. | S4-32 |
| 6 | The same input gives the same output, also with `work` and `existing` in another order | Done, S4-07 |
| 7 | Planning again from its own result changes nothing, also in a week that does not fit | S4-21 |
| 8 | Pinned blocks never move. Frozen ones move only if step 1 says they can't stay. | S4-21, S4-22 |
| 9 | A deadline moved **later** moves no block of another item, when both weeks fit | Done |
| 10 | A deadline moved either way changes nothing of other items after the later of the two dates, when both weeks fit | Done: unrelated days |
| 11 | An item short by 25 minutes or more has no opening of 25 minutes left before its deadline | S4-30, no false alarm |
| 12 | No movable block of a lighter item stands between the `earliest` and the `deadline` of an item that is short by 25 or more | PRD, "0.5% task" |
| 13 | One plan takes under 200 ms. With the wishes of 07b, up to 9 plans, under 500 ms. | - |

- **IMPLEMENT**: 2,000 weeks in `npm test`, 20,000 with the environment variable `PLAN_WEEKS=20000` and `cargo test --release`, before each release and after each change to these files.
- **IMPLEMENT**, a table test for the PRD's edge cases: everything due on one day; due in three hours, 45 minutes needed, now 3:00 pm (3:15 pm); the same with a frozen block from 3:30 to 4:30 (4:40 pm); no weight; no estimate; a task finished early (its blocks go, all others stay); no free time for four days; no work at all.
- **Tried already**: a throwaway JavaScript version of these steps, outside the repo, ran 9,000 generated weeks, each planned several times, with no break of rules 1 to 6 and 8 to 12. Rule 7 held in every week that fit. In overfull weeks it failed: 5 of 20,000 weeks moved blocks with nothing changed. That is why step 8 exists: with it, 20,000 weeks and 13,000 changed ones had no failure of rule 7, and rules 1 to 6, 11 and 12 still held. The slowest plan took 50 ms on this PC. In an extra check, about 7 in 1,000 weeks reported a shortage that a perfect plan without breaks and minimum lengths might have avoided. That is accepted. In overfull weeks, heavier work sometimes got a few minutes less than it would have had without the lighter work, because of the minimum lengths. 25 minutes or more: 5 in 1,981 overfull weeks. In 1 of 13,000 changed weeks, the shortage named was at least 25 minutes too large.
- **VALIDATE**: remove step 6 and see rule 12 fail; let one day be 24 hours and see rule 1 or 2 fail; remove step 8 and see rule 7 fail. A property test that can't fail proves nothing.

#### 04a, Task 7: Saving and showing it (S4-05, S4-06)
- **ACTION**: Build `build_input.rs`, `save_plan.rs`, `blocks.rs`, `describe_block.rs`, the route and the screens.
- **MIRROR**: SERVICE_AND_ROUTE_PATTERN, ACTIVITY_PATTERN, CALENDAR_ITEM
- **IMPLEMENT**, `build_input(db, now)`: the only place with time zones. Days from `start_of_day`; free time from `list_taken` and `free_slots` (25 minutes at least), cut at midnight; the limit from `day_limit`, else the setting for that weekday; `used` from today's ended blocks (not done: 0, not answered yet: their length).
- **IMPLEMENT**, `make_and_save_plan(db, { because }, now)`: build, plan, compare, save, in one transaction. Changed blocks are updated, new ones added, others get `removed_at`. One `plan_run` and one activity entry, only if a block changed: "Planned 10 h 45 in 10 blocks". 04b adds undo and the reasons.
- **IMPLEMENT**, `purpose`, rewritten for all blocks of an item that have not ended. Finished blocks count, so "second half" does not turn into "first half":

| Item | Text |
|---|---|
| One block | "Problem set 4" |
| Two | "Problem set 4, first half", "second half" |
| More | "Lab report, part 2 of 3" |
| Reading with pages, in parts | "Reading 3, part 1 of 2, about 10 pages" |
| Exam, quiz | "Study for Midterm 2: chapters 4 to 6, day 2 of 5" (with `covers`, if known). The last one: "Midterm 2: final review". |

- **IMPLEMENT**, `reason_text`, one line made when shown, in days on the school's calendar from today: "Exam in 4 days, worth 20%", "Due tomorrow, worth 2%". A weight from a group says "about". No weight known: left out. Then, if it applies: "started early, later days are full"; "nothing earlier was free"; "moved from Wednesday"; "you put it here".
- **IMPLEMENT**: links are the task's `web_url`, and its parent's. Section 6 adds slides. [Start] calls `start_block(db, id, now)` in `blocks.rs`, which stores `started_at` once, and opens the first link. The study screen is Section 5.
- **IMPLEMENT**: `today.rs` gets `list_blocks` instead of `[]`. `list_calendar` gets `study_block` items, with "pinned" and "finished" as marks. "Not in the plan" shows `read_short` in words.
- **VALIDATE**: example 1 end to end, from made-up courses to Today; a clock-change week; each row of both text tables; running and finished states in `pick_next`; Playwright: plan, open a block with the keyboard, change the estimate, plan again.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S4-01 around classes, busy times, quiet hours, before deadlines | 4, 5, 7 | Rules 1, 3 |
| S4-02 daily limit | 4, 5 | Rule 2 |
| S4-03 finish 24 hours before | 3, 4 | Example 1, moments table |
| S4-04 split, spread exams | 3, 4 | Example 1, pieces table |
| S4-05 purpose and links | 7 | Purpose table |
| S4-06 one-line reason | 7 | Reason rows |
| S4-07 same inputs, same plan | 4, 6 | Rules 6, 7, architecture test |
| S4-09 (S) preferred times, heavy blocks apart | 4 | Example 1, a day with no other place |
| S4-10 estimate that can be changed | 1, 2 | Estimate table, Playwright |
| S4-21 move little, 3 hours | 5 (step 8 too) | Example 3, rules 7 to 10 |
| S4-30 name what does not fit | 5, 7 | Example 2, rule 11 |
| S4-32 never drop silently, never break the limit | 5, 7 | Rules 2, 5 |
| Order of what comes first | 4, 5 | Rule 12, tie tests |
| Done: thousands of generated weeks | 6 | All 13 rules |
| Done: same inputs, same plan | 6 | Rules 6, 7 |
| Done: one deadline leaves unrelated days alone | 5, 6 | Example 3, rules 9, 10 |
| Edge cases in the PRD | 6 | Edge table. Closed for a week: 04b, Task 4. |
| All others | 04b | [Trace table there](#part-04b-living-with-the-plan) |

### Validation Commands
As in [part 01a](01-canvas-connection.plan.md#part-01a-foundation): `npm run check`, `npm test`, `npm run build`, `npm run test:e2e`, `npm run audit`. No test needs the internet or Ollama.

`architecture.rs` also fails if SQL outside `crates/engine/src/planner` names `study_block`, `plan_run` or `day_limit` (migrations and backup excepted).

### Acceptance Criteria
- [ ] Every trace row passes, and the two-owner tests of 01b cover the new routes
- [ ] 20,000 generated weeks pass
- [ ] On the user's real courses, [Plan my week] gives a week the user would accept, or the reasons why not are written down

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Estimates are far off at first | High | Medium | Shown as guesses, one tap to change, learned in 04b |
| The plan is right but feels wrong | Medium | High | Preferred times, calm days, and one real week in 04b, Task 9 |
| A small rule change breaks a rare case | Medium | High | Generated weeks on every test run |

### Notes
- **For 04b**: `make_plan` is cheap, so "what if" questions simply run it again.
- **For Section 7**: a catch-up is one more `WorkItem` from `collect_work.rs`, with `target` before the next class. Its blocks have no `task_id`; `work_key` names the class.
- **For Section 9**: extra time is a second pass after the finished plan ([09b](09-grades.plan.md#part-09b-grades-that-help), Task 1). Don't raise `weight` or `need`: weight decides who goes short, so a weak course could push out exam study of another.
- **For Section 10**: exam topics replace the exam row of the purpose table. Ten-minute reviews are no work item: `build_input` keeps their minutes out of each day's `limit` ([10a](10-study-mode.plan.md#part-10a-focus-sessions-notes-cards-and-reviews), Task 6).
- **Confidence**: 9 out of 10 for the rules, which were tried out. 7 out of 10 that the first real week feels right.

## Part 04b: Living with the plan
### Summary
The plan of [04a](#part-04a-making-the-plan) follows real life: it replans by itself when something changes, moves as little as possible, says what it did, and can be undone. The student can pin, move and skip blocks, be sick, and choose what gives when a week is too full. It learns how long things really take. It ends with the checks that close Section 4.

### User Story
As a student, I want the plan to adjust when I skip a block or a date moves, and to tell me early when a week is impossible, so that I never have to rebuild it.

### Problem -> Solution
A plan is right for about a day -> small, explained, undoable changes, and honest choices when it does not fit.

### Metadata
- **Complexity**: Large (about 25 small files)
- **Source PRD**: [docs/prd/04-planner.md](../prd/04-planner.md): S4-08, S4-11, S4-12, S4-20 to S4-26, S4-30, S4-31
- **Needs first**: [04a](#part-04a-making-the-plan)

### What Section 0 decides
Nothing. No part of this uses AI (Task 8 says why). 0D matters only for Section 5.

### UX Design
```
TODAY                                              NEEDS YOU
 Plan changed: 1 block moved.  [What?] [Undo]      There is not enough time before Wed night:
STUDY                                              1 h 30 too much.
 12:00  Chem problem set 4, first half             Not in the plan: 30 min of Chem problem set 5,
        How did it go?                             1 h of Stats quiz
        [Done] [Need more time] [Didn't do it]     [Study 4 h 30 on Wed instead of 3 h]
  2:00  History reading 3      [Start] [...]       [Make Monday a normal day again]
                                                   [Shorten Chem problem set 5 to 1 h 30 (worth 2%)]
 [Light day] [I have extra time] [Sick or away]    [Leave these out: as the plan is now]
                                                   [I'll handle it myself]   [Not now]
```
```
WHAT CHANGED                                       BLOCK MENU [...]
Because: Lab report is now due Wed Oct 7           [Move to...]  [Pin here]
  Lab report, second half                          [Not now, later]
    was Thu 12:15, now Tue 1:10                    [Shorten the task...]
Nothing else moved.            [Undo]
```
| Touchpoint | Behavior |
|---|---|
| Past blocks without an answer | One quiet line each on Today. No red, no count of failures (PRD rule 9). |
| Activity | One entry for each plan that changed something, with its reason and [Undo] |
| Settings, How much it does alone | New switch: "Change my plan by itself / ask me" |

### Mandatory Reading
[Part 04a](#part-04a-making-the-plan), all of it. [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar): CHANGE_SIGNAL. [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link): QUESTION_CONTRACT, Task 5. [Part 01a](01-canvas-connection.plan.md#part-01a-foundation): ACTIVITY_PATTERN, JOB_PATTERN. [Part 02c](02-course-knowledge.plan.md#part-02c-syllabus-review-hidden-deadlines-and-coverage), Task 5.

### External Documentation
No external research needed. Everything here is our own rules on our own data.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: ACTIVITY_PATTERN, JOB_PATTERN, SERVICE_AND_ROUTE_PATTERN, TEST_STRUCTURE (01a), QUESTION_CONTRACT (02b), CHANGE_SIGNAL (03a), MAKE_PLAN, STUDY_BLOCK (04a). This plan adds two, also **planned, not yet real code**.

#### REPLAN_PATTERN
```rust
// crates/engine/src/planner/replan.rs
pub fn request_plan(db: &OwnerDb, now: Timestamp) -> Result<()>;          // "a plan is needed". Cheap, called inside any transaction.
pub fn replan_if_needed(db: &OwnerDb, now: Timestamp) -> Result<Option<PlanChange>>;   // does nothing without a request
pub struct PlanChange { pub run_id: Id, pub moved: Vec<BlockChange>, pub added: Vec<BlockChange>, pub removed: Vec<BlockChange>, pub shortened: Vec<BlockChange> }
registry.register_change_handler("planner", |db, change, now| if change.area != Area::Plan { request_plan(db, now) } else { Ok(()) });
```
`plan_request` has at most one row per owner: `first_at`, `last_at`. After a plan that changed blocks, the planner announces the new area `plan`, so Section 5 can redo its queue.

#### BLOCK_ACTIONS
```rust
// crates/engine/src/planner/block_actions.rs - the only ways to act on a block. Sections 5, 8 and 10 call these. All have undo.
pub enum BlockAnswer {
    Done { actual_minutes: Option<u32>, is_all_finished: Option<bool> },
    MoreTime { more_minutes: u32, actual_minutes: Option<u32> },
    NotDone,
}
pub fn answer_block(db: &OwnerDb, id: &Id, answer: BlockAnswer, now: Timestamp) -> Result<()>;
pub fn skip_block(db: &OwnerDb, id: &Id, now: Timestamp) -> Result<()>;              // "not now, later", before or during it
pub fn move_block(db: &OwnerDb, id: &Id, starts_at: Timestamp, now: Timestamp) -> Result<Vec<MoveWarning>>;   // pins it there
pub fn set_pinned(db: &OwnerDb, id: &Id, is_pinned: bool, now: Timestamp) -> Result<()>;
// crates/engine/src/planner/day_actions.rs
pub fn clear_days(db: &OwnerDb, days: &DayRange, kind: AwayKind, now: Timestamp) -> Result<()>;     // Sick | Away
pub fn set_light_day(db: &OwnerDb, on: Date, now: Timestamp) -> Result<()>;
pub fn add_extra_time(db: &OwnerDb, minutes: u32, now: Timestamp) -> Result<()>;     // today
pub fn clear_day_limit(db: &OwnerDb, on: Date, now: Timestamp) -> Result<()>;        // back to normal
```

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/migrations/0008-replanning.sql` | CREATE | `plan_request`, `time_sample` |
| `crates/engine/src/planner/`: `replan.rs`, `undo_plan.rs`, `block_actions.rs`, `day_actions.rs`, `planner_questions.rs`, `learn_times.rs`, `project_steps.rs` | CREATE | Behavior |
| `crates/rules/src/planner/`: `compare_plans.rs`, `find_choices.rs`, `pull_forward.rs`, `learned_estimate.rs`, `propose_steps.rs` | CREATE | Pure rules |
| `crates/engine/src/planner/`: `estimates.rs`, `collect_work.rs`, `save_plan.rs`, `routes.rs`; `crates/engine/src/core/changes.rs`, `activity.rs`, `app.rs`, `settings.rs` | UPDATE | Learned value, waiting minutes, undo; area `plan`; `list_activity_since`; one router layer; `change_plan` |
| `src/web/planner/`: `PlanChanged.tsx`, `AnswerBlock.tsx`, `MoveBlock.tsx`, `DayButtons.tsx`; `BlockRow.tsx`, `BlockPanel.tsx` | CREATE; UPDATE | Screens |
| `tests/engine/planner/`, `tests/e2e/section-4.spec.ts` | CREATE | One story with a moving clock |

### NOT Building
- Reminders and messages about blocks, the study screen with a timer, snoozing from the phone (Section 5).
- Marking classes missed on sick days (Section 7), typed requests (Section 8).
- Limits for each course, streaks, scores for following the plan, a history chart.

### Step-by-Step Tasks

#### 04b, Task 1: When it replans (S4-20)
- **ACTION**: Write migration `0008` and `replan.rs`.
- **MIRROR**: REPLAN_PATTERN, JOB_PATTERN
- **IMPLEMENT**, what asks for a plan: any `announce_change` (a deadline, estimate, hand-in, class, busy time, break, limit or quiet hour); every action in BLOCK_ACTIONS; a new day on the school's clock; waking or starting; a block without an answer 2 hours after its end, which gets `no_answer` at that moment.
- **IMPLEMENT**, when it runs, so that many changes become **one** plan:

| Where the change came from | It runs |
|---|---|
| The student did something | Once, right after that request has been saved and before the answer is sent: one layer on the router in `app.rs`, for every successful request that is not a GET, from window or phone |
| In the background (sync, calendar link) | From the job that ticks every minute: 60 seconds after the last change, or 10 minutes after the first |

- **IMPLEMENT**: skip it when nothing a plan depends on changed: a hash of days, work and future blocks, without the time, equals `input_hash` of the last run. Most syncs end here. The hash is taken **after** saving, from the blocks as they now stand, and again after undoing a plan. Taken before, it would differ after every plan that moved something, and the same week would be planned twice.
- **Nothing changed means nothing moves**, by two locks: this hash, and step 8 of 04a, which keeps the old blocks unless a heavier item really gains. The second also covers a block that simply ended, or a new day.
- **IMPLEMENT**: with the setting `change_plan: "asks"`, the run is stored as `proposed`, and the question `plan_change` shows the list with [Change the plan] and [Leave it]. A newer proposal replaces it. A block whose time is now taken is marked "overlaps your class" until then.
- **GOTCHA**: a failure in planning must not undo the student's change. The change is saved first, the request row stays, the status line says "The plan could not be updated", and the job tries again.
- **GOTCHA**: a GET never plans, not even Today after midnight. The new-day request does that.
- **VALIDATE**: a sync that moves 20 dates in 4 courses (one run, one entry); a title change (none); a title change right after a plan that moved blocks, in an overfull week (none); a change during a running sync; planning fails (change saved, problem shown); 5 days asleep (one run).

#### 04b, Task 2: What changed, and undo (S4-24)
- **ACTION**: Build `compare_plans.rs` and `undo_plan.rs`.
- **MIRROR**: ACTIVITY_PATTERN
- **IMPLEMENT**: `compare_plans(before, after)`, pure, by block id: moved, shortened, added, removed. The reason lists the activity entries since the last plan, at most 3, "and 4 more". Without any: "A new day" or "A block was not answered". Changed words alone are not a change.
- **IMPLEMENT**, two ways back:

| The student undoes | What happens |
|---|---|
| **The change** (the date, the busy time, later "missed") | Take the run made for it. If all entries behind that run are now undone: each block of other work that it moved, shortened or removed (`changes`), and that still stands exactly where it left it, goes back to its place in `before`; one that it added goes. Started, finished or since moved or pinned blocks stay, and so does one whose old time has passed. Then a normal replan checks them all. Nothing else happened since: the plan is exactly as it was. Something did: the later change stays, and the rest goes back as far as possible. Entries of that run that are not undone: only the normal replan. |
| **The plan** (the entry "Plan changed") | Only for the latest run, otherwise `conflict`. The blocks of `before` that have not started come back. Those that had moved are pinned, so the app does not move them again. One that can't stand there any more (time taken, deadline passed) stays as it is now, and the message says so. |

- After undoing a plan nothing is planned again until the next change. Work without a block is shown under "Not in the plan" with [Plan it].
- **VALIDATE**: move a deadline, undo it: every block has its old id and time. The same with a new busy time, and with two changes of which one is undone (normal replan). Undo a plan, then a sync without changes (nothing moves). Undo an older one (`conflict`).

#### 04b, Task 3: The student's own hand (S4-22)
- **ACTION**: Build the pin, move and skip parts of `block_actions.rs`, and `MoveBlock.tsx`.
- **IMPLEMENT**: moving is a form with day and time, and it pins. It is never refused, except into the past. It warns: "overlaps Stats", "after the deadline", "Wednesday is then 30 minutes over your limit". The app itself never does any of these.
- **IMPLEMENT**, `skip_block`: like "didn't do it", but before its end. The item's `earliest` is then the end of the skipped block, or the plan would put it right back.
- **IMPLEMENT**, a pin that causes a problem: one question `pinned_problem:<block_id>` from `pinned_problems`: "Your pinned block Chem, Wed 12:00, now overlaps a class." [Let the app move it] [Keep it] [Remove it]. Until then it stays. If the item is finished, the block goes without asking.
- **VALIDATE**: a pin through ten replans; a class moved onto it (one question); a deadline before it; unpin and replan; keyboard only.

#### 04b, Task 4: How did it go, and moving once (S4-11, S4-23)
- **ACTION**: Build `answer_block`, `AnswerBlock.tsx`, and two questions in `planner_questions.rs`.
- **IMPLEMENT**: answers are offered from the block's start until a week after its end.

| Answer | Effect |
|---|---|
| Done | `actual_minutes` is the length, or what the student types. Was it the item's last block: `work_done` is set. |
| Done, "All finished" (shown if more blocks are planned) | `work_done`. The other blocks go, and the freed time stays free. |
| Need more time: [30 min] [1 h] [2 h] [Other] | Estimate = time spent so far + time still planned + this. For work that is not a task, Section 7's `work_store.rs` keeps estimate and "finished". |
| Didn't do it, `skip_block`, or no answer after 2 hours | See below |

- **IMPLEMENT**, "move once". A block that was not done gives its minutes back to `need`. The next blocks of that item, earliest first, get `was_moved` until those minutes are covered, and the old block is settled (`is_settled`). New blocks go to later days first, so tonight's block usually goes to tomorrow, as in the PRD's week. If later days are too full to finish in time, a piece can still land later today.
- **IMPLEMENT**: a block with `was_moved` that is not done again is **not** planned a third time. Its minutes wait outside `need`, "Not in the plan" shows them, and one question `unfinished_work:<work_key>` asks: "Lab report, second half, has not happened twice." with its deadline as `relevant_on`:

| Option | Effect |
|---|---|
| [Keep it] | The minutes go back into `need`, as new ones |
| [Shorten it to 30 min] | Half goes back, rounded up to 5 and at least 25. The estimate falls by the rest. Not offered at 25 or less. |
| [Drop it] | The estimate falls by these minutes. If nothing is left: `work_done`. |

- **IMPLEMENT**, away for a week: if the last run is more than 3 days old, the next one is fresh: all blocks that are not pinned are left out of `existing`, and old ones without an answer are settled without `was_moved`. One question `old_work` covers all: "You were away from the app for 8 days. Is any of this finished?", with the items as evidence, [None, plan them again] [All of it is finished]. Until then they are planned. Single ones are marked done on their own rows.
- **IMPLEMENT**: a sick, away or light day, and every move by the app, never count as "not done".
- **GOTCHA**: "done" for a block says nothing about handing in. The deadline row still says NOT HANDED IN.
- **GOTCHA**: a late answer "done" after `no_answer` must take the moved block away again. It does, since `need` falls and step 1 of 04a removes the last movable block.
- **VALIDATE**: each row; the story "Wednesday 9 pm skipped, Thursday, skipped again, one question"; two different blocks of one item each skipped once (both move, no question); 8 days closed with 6 old blocks (one question); undo of each answer.

#### 04b, Task 5: Sick, away, light, extra (S4-25, S4-26)
- **ACTION**: Build `day_actions.rs`, `pull_forward.rs`, `DayButtons.tsx`.
- **IMPLEMENT**: each writes `day_limit` for the days and asks for a plan, with one undo for all of them.

| Button | Limit of the day | Notes |
|---|---|---|
| Sick, away (today or a range) | 0 | Blocks within 3 hours go too: the student asked for it. Pinned ones ask (Task 3), with "you are away" as the reason. |
| Light day | Half, rounded to 5 | |
| Extra time: [30 min] [1 h] [2 h] | The larger of the normal limit and what is planned plus this | `pull_forward` below |

- `pinned_problems` gets a third kind for this, `day_closed`: a pinned block on a sick or away day.
- **IMPLEMENT**, `pull_forward(input, plan, minutes)`, pure: go through the movable blocks after today in the usual order of items, then by start. Move each whole block that still fits into the minutes and has a place today (04a, "the time in a day"). Nothing is split. Nothing fits: "Nothing to bring forward. Enjoy the time."
- **Example**, from example 1 in 04a: Monday, 7:30 am, "I'm sick today". The two problem set blocks go. They are due Tuesday night, so step d places them on Tuesday at 1:10 pm and, after work, 7:00 pm. With the reading that is 165 of 180 minutes. The other eight blocks do not move. In the week view: "2 blocks moved: you are sick today."
- **VALIDATE**: this example; three away days with a deadline inside (does not fit, Task 6); light day with 2 hours planned; extra time with only pinned blocks; undo each.

#### 04b, Task 6: When it does not fit (S4-30, S4-31)
- **ACTION**: Build `find_choices.rs` (pure) and the question `does_not_fit`.
- **MIRROR**: QUESTION_CONTRACT
- **IMPLEMENT**: one question for each `tight_on`, key `does_not_fit:<day>`, right after the plan that found it. It names the total and each item with its minutes. `expires_on` is that day. It is withdrawn as soon as everything fits.
- **IMPLEMENT**, `find_choices(input, output, tight_on)`. A choice is offered only if `make_plan` with that change leaves nothing of 25 minutes or more short for that day. At most one of each kind:

| Choice | How it is found | Cost shown |
|---|---|---|
| Raise the limit | For each day up to `tight_on` that is not sick, away or light: the smallest raise in steps of 15 that works, at most 3 hours more and 6 hours in all. The smallest raise wins, then the later day. | "Study 4 h 30 on Wed instead of 3 h" |
| Start earlier | A light day before it, back to normal | "Monday is no longer a light day" |
| Move a fixed block | A pinned or frozen block of another item before `tight_on`, let go | "Moves your pinned block" |
| Shorten | The lightest item with a need by then that can lose the whole shortage and keep 25 | "worth 2%", or "weight not known" |
| Skip | Only if nothing can be shortened: the lightest item whose whole need covers it | The same |
| Leave these out | Always: exactly what the plan does now. The estimates fall by the missing minutes. | Names them |
| I'll handle it myself | Always. Nothing changes, and it is not asked again. | - |

- If no single raise is enough, the best one is offered with what would still be missing.
- **Why "start earlier" is rare**: the planner already starts earlier by itself whenever there is room (04a, steps c and d). What is left to offer is time the student has closed.
- **IMPLEMENT**: an answer runs the change through `day_limit`, `set_user_value` or `set_pinned`, then replans, with one undo. The option holds what was offered, such as `raise:2026-10-07:270`, and the handler refuses any other value.
- **IMPLEMENT**, if the student ignores it: the plan already is the best one inside the limits, by weight. The missing part stays under "Not in the plan" on Today and in the task's panel, and Section 5 puts it in the Sunday message. If room appears, the next plan uses it and the question goes. When the day has passed, both go quietly. Nothing is dropped from the task list, and the limit is never broken.
- **IMPLEMENT**, no nagging: `evidence_hash` is the day and each item with its minutes rounded up to 30. So 5 minutes more do not ask again, another item does.
- **Example**, from example 2 in 04a (90 too much before Wednesday night). All were worked out and checked:

| Choice | Result |
|---|---|
| Wednesday 3 h to 4 h 30 | 450 + 90 = 540. All fits. 4 h 15 still leaves 25 minutes of the quiz out. |
| Monday normal | 90 more on Monday. All fits. |
| Shorten problem set 5 from 3 h to 1 h 30 | 540 - 90 = 450. All fits, the quiz has its hour. The quiz itself is lighter but has only 60, so it can't lose 90. |
| Leave these out | Problem set 2 h 30, no quiz study |

- **VALIDATE**: this table; two overloaded days (two questions); days without any free time (no raise offered); ignored for a week; answered "myself", then a new item (asks again); a hand-made option value (refused).

#### 04b, Task 7: Learning real times (S4-12, S)
- **ACTION**: Build `learn_times.rs` and `learned_estimate.rs`.
- **IMPLEMENT**: when an item becomes `work_done` and has at least one answered block, a `time_sample` is stored: task, course, kind of work (the rows of 04a, Task 2, with midterm and final apart), minutes in all, `units` (pages, or 250-word parts), day. The student is shown "It took 2 h 10 in all. [Change]", because work outside of blocks counts too. No question, no pop-up.
- **IMPLEMENT**, `learned_estimate(samples, units)`, pure: the same course and kind, the last 5, **at least 3**. The middle value (with 4: the average of the middle two), rounded up to 5. For readings and essays with a known length, the middle of minutes per unit, times the units. No averages over courses, no weights, no trend.
- **IMPLEMENT**: shown as "Your chem problem sets take about 2 h 30 (last 4: 2 h, 2 h 20, 2 h 40, 3 h)". It is used only for items on which no time was spent, and never over the student's own value. [Forget these times] in Settings.
- **GOTCHA**: samples under 10 minutes are left out: a tap on "done" is not a measurement.
- **VALIDATE**: 2 samples (starting value); 120, 140, 160, 180 (150); one night of 600 among five (does not matter); pages; another course is not mixed in; undo of "done" removes the sample.

#### 04b, Task 8: Steps for big assignments (S4-08, S)
- **ACTION**: Build `propose_steps.rs` (pure), `project_steps.rs`, and the question `project_steps`.
- **What is code and what is AI**: all of it is code. The only AI part exists already: 02c reads a description, and the student accepts dates such as "outline due Friday". Those are child tasks and are used as they are. A small model asked to invent steps for an essay would give the same three words as a fixed list, but slower and sometimes wrong.
- **IMPLEMENT**: asked once for an item of type project or assignment with an estimate of 5 hours or more, at least 7 days until its deadline, and no child tasks:

| Kind, by words in the title | Steps, with their share of the estimate |
|---|---|
| Essay, paper, report | Outline and sources 25%, draft 50%, revise and finish 25% |
| Presentation, slides, talk | Content 40%, slides 35%, practice 25% |
| Anything else | First part 35%, second part 40%, finish and check 25% |

- **IMPLEMENT**, dates: from today to `target`, each step is due at the end of the day at which its running share is reached, rounded down, and at least one day after the step before. The last step is the assignment itself, with its real deadline.
- **IMPLEMENT**, the question shows the steps with dates: [Use these steps] [Keep it whole]. Yes calls `add_task` for each step but the last, with `parent_task_id`, its date, its estimate and the parent's type, in one undo. They are the student's own items: each can be changed or hidden, "your own step" stands next to them, and they are never "not handed in".
- **Example**: today Mon Oct 5, history essay due Mon Oct 19, 11:59 pm, 8 hours. Target Sun Oct 18, 13 days away. Outline (25%): 3.25 days, so Thu Oct 8, 2 h. Draft (75%): 9.75 days, so Wed Oct 14, 4 h. The essay keeps 2 h, due Oct 19.
- **VALIDATE**: this example; 5 hours exactly and just under; a child accepted from a description (not asked); declined (never again); the parent's deadline moves by a week (steps stay, and the question offers new dates once); undo.

#### 04b, Task 9: Whole-section proof
- **ACTION**: Write the tests and run the checks that close Section 4.
- **IMPLEMENT**, one story with a moving clock: Sunday plan; Tuesday's date change through an announcement is accepted, one block moves, a pinned one does not; Wednesday's 9 pm block is skipped and moves to Thursday; a busy time is added on Saturday; sick on Friday; the week becomes too full, one choice is taken; undo it. After each step: the 13 rules of 04a hold, and only the blocks named moved.
- **IMPLEMENT**: 500 generated weeks with 10 random actions each (answer, skip, pin, move, sick, date change, undo), checked the same way after every action. Blocks the student placed are left out of rules 1 to 4.
- **IMPLEMENT**: with 200 items, a change is saved, planned and answered in under 500 ms.
- **IMPLEMENT**: keyboard, phone width, screen reader names and axe for the new screens, as in 03b, Task 7. Two owners over every new route.
- **VALIDATE** by the user: one real week. Each evening, note the minutes spent changing the plan, and why. Under 10 minutes in all, and every change the app should have known is a bug or a missing rule. If the plan was not followed, write down why before changing any number.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S4-08 (S) steps the user confirms | 8 | Steps example |
| S4-11 how did it go | 4 | Answer table |
| S4-12 (S) learn real times | 7 | Sample tests |
| S4-20 replan on change | 1 | One test per trigger |
| S4-21 move little, 3 hours | 1, 9; 04a, 5 | Story, rules 7 to 10 |
| S4-22 pinned never move, ask | 3 | Pin tests |
| S4-23 move once, then ask | 4 | Skipped twice |
| S4-24 what changed, why, undo | 2 | Both ways back |
| S4-25 sick, away | 5 | Sick example |
| S4-26 (S) light day, extra time | 5 | Day table |
| S4-30 say so at once, name it | 6; 04a, 5 | Question right after the plan |
| S4-31 choices with their cost | 6 | Choice table |
| S4-32 never silently | 6 | Ignored for a week |
| S4-01 to S4-07, S4-09, S4-10 | 04a | [Trace table there](#part-04a-making-the-plan) |
| PRD part 4: "Acts" can be switched to "Asks" | 1 | `asks` mode |
| Edge: finished early | 4 | "All finished" |
| Edge: closed for a week | 4 | 8 days |
| Edge: no free time for several days | 5, 6 | Three away days |
| Done: generated weeks, same plan, unrelated days | 9; 04a, 6 | 13 rules |
| Done: one real week, under 10 minutes | 9 | By the user |

Section 4 has no L items.

### Validation Commands
As in [part 01a](01-canvas-connection.plan.md#part-01a-foundation): `npm run check`, `npm test`, `npm run build`, `npm run test:e2e`, `npm run audit`. No test needs the internet or Ollama.

`architecture.rs` also covers `plan_request` and `time_sample`, as 04a does for its tables.

### Acceptance Criteria
- [ ] Every trace row passes, and the hand check is written down with its dates and minutes
- [ ] The four "Done when" lines in the PRD are ticked, one of them by the user
- [ ] The Section 4 row in `docs/PRD.md` part 6 is updated

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| The plan changes too often to be trusted | Medium | High | One run for many changes, kept blocks, no entry without a change |
| The student stops answering blocks | High | Medium | Two hours, then it moves once, then one question. Nothing piles up. |
| Too many questions in a bad week | Medium | Medium | One per overloaded day, one per item, one for a week away |
| Learned times are wrong because work happened elsewhere | Medium | Low | The total is shown and can be changed, at least 3 samples, middle value |

### Notes
- **For Section 5**: use `list_blocks`, `read_short`, `answer_block`, `skip_block`, `move_block`, and the area `plan` to redo the queue. Snooze is `move_block`, which pins.
- **For Section 7**: undoing "missed" gives the old plan back through Task 2. "Sick Monday to Wednesday" is `clear_days` plus attendance.
- **For Section 8**: every action here is one function. "Push tonight to tomorrow" is `skip_block` or `move_block`, with the warnings as the answer.
- **For Section 10**: "was the study time right?" after an exam writes a `time_sample`.
- **Confidence**: 8 out of 10. The rules are plain. Whether two hours, half a limit and one move feel right is only known after the real week.
