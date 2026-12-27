# Implementation plan: Section 3, Calendar and Today

The one plan for this section. It has 2 parts, built in this order. Finish one part, run its checks and commit before starting the next.

| Part | What works after it |
|---|---|
| [03a Time, classes and the calendar](#part-03a-time-classes-and-the-calendar) | Classes, exams, breaks and busy times in one calendar |
| [03b Today, Needs you and quick add](#part-03b-today-needs-you-and-quick-add) | One page says what is next, what is due, and what needs an answer. Quick add. |

Inside a part, "this plan" means that part, and "Task 3" means that part's Task 3. A task in another part is written with its label, such as "03a, Task 3".

## Needs the user

### For part 03a
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | Last day of class, finals week, holidays, and any day that follows another day's schedule | Taken from Canvas and the syllabuses, and one question asks you to check the last day of class |
| 2 | Which calendar do you use, if any? You paste its private link into Settings yourself, never into a chat. | None. Everything works without one. |
| 3 | Do all-day events in your own calendar block time? | No. They are shown at the top of the day. Birthdays would otherwise block whole days. |
| 4 | Quiet hours | 10 pm to 8 am, from PRD part 8 |
| 5 | Weeks start on | Monday, the same as "week 5" in 02a |

### For part 03b
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | **Find three people who have never seen the app**, for the five-second test in Task 7 | Section 3 stays open until it is done |
| 2 | Use it for one normal week without opening Canvas to see what is due | The same |
| 3 | When is something urgent enough to come before your next class? | Due within 3 hours and not handed in, unless a class starts within 30 minutes |
| 4 | Work that is past its deadline and not handed in | One folded line, "Past their deadline (2)", for 7 days. After that only on the course page. |

## Part 03a: Time, classes and the calendar
### Summary
Turn class times, breaks, exams, busy times and a personal calendar into one timetable the app can trust. Class meetings become real records that can be moved or cancelled one at a time, and no update ever undoes that. It ends with week, month and semester views, and the list of free time the planner will use. [03b](#part-03b-today-needs-you-and-quick-add) builds Today, Needs you and quick add on it.

### User Story
As a student, I want my classes, deadlines and other commitments in one calendar that survives holidays, odd weeks and moved classes, so that I can see my week and trust it.

### Problem -> Solution
Section 2 knows "Tue and Thu, 10:00, Room 204" and a list of deadlines -> dated class meetings, exams with a place in the day, busy times, and views that show them.

### Metadata
- **Complexity**: Large (about 35 small files)
- **Source PRD**: [docs/prd/03-calendar-and-today.md](../prd/03-calendar-and-today.md): S3-20 to S3-27
- **Needs first**: [02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), and [02c](02-course-knowledge.plan.md#part-02c-syllabus-review-hidden-deadlines-and-coverage) for class times read from a syllabus
- **Part 9 proofs**: none are assigned to Section 3

### What Section 0 decides
| Result | What changes here |
|---|---|
| 0C: no model reads syllabuses well enough | Nothing. Class times are typed in once per course (Task 3). |
| 0A: Canvas gives no time zone, or no term dates | Nothing. The setting `school_time_zone` and the question in Task 3 cover both. |
| 0D: the phone can't reach the PC | Nothing. Views are built for phone width anyway. |

### UX Design
```
DESKTOP, week                       [Today] [<] Oct 5 - 11 [>]   Week | Month | Semester
Show: [x]Bio [x]Chem [x]Stats   [x]Classes [x]Deadlines [x]Exams [x]Busy    [+ Busy time]
+-------+-------------+--------------+-------------+--------------+----- ...
|       | Mon 5       | Tue 6 TODAY  | Wed 7       | Thu 8        |
| DUE   |             | Chem PS 4    | Hist reading|              |
|       |             |  11:59 pm    |             |              |
| 10 am | Bio lecture |              | Bio lecture |              |
|       | Room 12     |              | CANCELLED   |              |
| 11 am |             | Stats lecture|             | Stats lecture|
|       |             | Room 204     |             | MOVED, Rm 7  |
|  4 pm |             | Busy: work   |             | Busy: work   |
+-------+-------------+--------------+-------------+--------------+
Times are your school's (New York).          <- only if this device is in another zone
```
```
PHONE, week (a list, no grid)       PHONE, month                   SEMESTER, both widths
| < Oct 5 - 11 >  [Week v]   |      | < October >  [Month v]  |    Week 7  Oct 5   2 due          light
| M5 T6* W7 T8 F9 S10 S11    |      | M  T  W  T  F  S  S     |    Week 8  Oct 12  1 exam, 3 due  normal
| TUE OCT 6, TODAY           |      | 5  6* 7  8  9  10 11    |    Week 9  Oct 19  3 exams, 2 due HEAVY
|  Due 11:59 pm  Chem PS 4   |      |    2  1     1           |      3 exams between Oct 19 and 23
|  11:00  Stats, Room 204    |      | (number = things due)   |    Week 10 Oct 26  nothing due yet
|  4:00-7:00  Busy: work     |      | TUE OCT 6               |    4 items have no date and are not
| WED OCT 7                  |      |  Due 11:59 pm Chem PS 4 |    shown here. [See them]
|  Bio lecture CANCELLED     |      |  11:00 Stats, Room 204  |
```
```
CLASS PANEL (side panel on desktop, full screen on phone)
Stats lecture, Thu Oct 8                                              [Close]
11:00 - 12:15, Room 7        MOVED by you on Oct 2. Was Room 204.  [Put it back]
From: syllabus, page 1: "TTh 11:00-12:15, Room 204"        [Open in Canvas]
[Cancel this class]  [Move this class]  [Change every Stats lecture...]
```
| Touchpoint | Behavior |
|---|---|
| Any item | Opens a panel with its source, link, history, [Change] and [Hide]. A deadline opens 02b's `TaskPanel`. |
| Course page | New "Class times" part: each pattern with [Change], and [Add class time] |
| Calendar, "School days" | Breaks, finals week, and "this Tuesday follows a Monday schedule" |
| Settings, Calendars | Personal calendar links: paste, last update, [Replace], [Remove] |

### Mandatory Reading
[Part 01a](01-canvas-connection.plan.md#part-01a-foundation): all patterns, Task 7. [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents), Task 4. [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link): TASK_VIEW, QUESTION_CONTRACT, Tasks 1, 4, 5 and 6. `docs/plans/SHARED.md`. `docs/prd/03-calendar-and-today.md`.

### External Documentation
Checked 2026-12-26, except the row marked unverified. Canvas's own documentation was not opened.

| Topic | Source | Key takeaway |
|---|---|---|
| Local time to a moment | [`jiff`, disambiguation](https://docs.rs/jiff/latest/jiff/tz/enum.Disambiguation.html), checked 2026-12-27 | The default, `Compatible`, takes the later time when a clock time is skipped, and the earlier one when it happens twice |
| Busy or free | [RFC 5545, TRANSP](https://icalendar.org/iCalendar-RFC-5545/3-8-2-7-time-transparency.html) | `TRANSPARENT` does not take up time. Not given means `OPAQUE`, which does. |
| Repeating events | [`rrule`](https://docs.rs/rrule/latest/rrule/), checked 2026-12-27 | Works out `RRULE`, `RDATE` and `EXDATE`, with a limit on how many it gives. Changed single events (`RECURRENCE-ID`) are ours, as built in 02b, Task 6. |
| Google link | [Help](https://support.google.com/calendar/answer/37648?hl=en) | Calendar's settings, "Integrate calendar", "Secret address in iCal format". Can be reset. A school account may hide it. |
| iCloud and Outlook links | [Apple](https://support.apple.com/guide/icloud/share-a-calendar-mm6b1a9479/icloud), [Microsoft](https://support.microsoft.com/en-us/outlook/share-your-calendar-in-outlook-on-the-web) | Both make a read-only link that **anyone who has it can open**. Read in search results only. |
| How often those services refresh their link | - | **Unverified**. The panel shows our last update, and does not promise more. |
| Reflow and target size | [WCAG 1.4.10](https://www.w3.org/WAI/WCAG22/Understanding/reflow.html), [2.5.8](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html) | No sideways scrolling at 320 px, unless the layout truly needs two dimensions. Targets at least 24 by 24 px. |

#### Build or use a library
Licences and dates from the npm registry, 2026-12-26.

| Option | Facts | Verdict |
|---|---|---|
| **Our own week and month views** | About 5 small files: a CSS grid, a table and lists. No new package. | **Chosen** |
| [FullCalendar 7](https://fullcalendar.io/license) | MIT (premium parts are not). [Accessibility page](https://fullcalendar.io/docs/accessibility): events can't be reached by keyboard unless switched on, and it says nothing about how the grid is read aloud. | The fallback, if our week grid takes more than two days |
| `react-big-calendar` 1.20 | MIT, brings 15 packages, among them three for dates | No |
| `@schedule-x/react` 4 | MIT, needs Preact, signals and a date polyfill | No |

**Why our own:** these views only show things. There is no dragging: moving a class or block is a form, which also works by keyboard. Rust already works out the school's day and time for each item, so the screen does no time zone work. On a phone the week is a list, which no library gives us as plain headings and lists.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: NAMING_CONVENTION, REPOSITORY_PATTERN, SERVICE_AND_ROUTE_PATTERN, ACTIVITY_PATTERN, TEST_STRUCTURE (01a), IMPORT_PATTERN (01b), FACT_MODEL, TASK_VIEW, QUESTION_CONTRACT (02b). This plan adds four, also **planned, not yet real code**.

#### CLASS_MEETING
Two tables with two writers, the same idea as `source_record` and `fact`. The app owns the first, the student owns the second, and what is shown is both together.
```sql
CREATE TABLE class_meeting (          -- written only by regenerate_meetings, and by "add one class"
  owner_id TEXT NOT NULL REFERENCES owner(id), id TEXT NOT NULL, course_id TEXT NOT NULL,
  entry_id TEXT,                      -- the 'meeting' course_entry it comes from. Null: the student added this one.
  occurrence_on TEXT NOT NULL,        -- the day the pattern gave. Never changes, even when the class is moved.
  kind TEXT NOT NULL, room TEXT, starts_at TEXT NOT NULL, ends_at TEXT NOT NULL,
  state TEXT NOT NULL,                -- expected | dropped (the pattern no longer gives this day)
  created_at TEXT NOT NULL,
  PRIMARY KEY (owner_id, id),
  UNIQUE (owner_id, entry_id, occurrence_on),
  FOREIGN KEY (owner_id, course_id) REFERENCES course(owner_id, id),
  FOREIGN KEY (owner_id, entry_id) REFERENCES course_entry(owner_id, id)
) STRICT;
CREATE TABLE meeting_change (         -- written only by the student's own actions. regenerate_meetings never touches it.
  owner_id TEXT NOT NULL REFERENCES owner(id), meeting_id TEXT NOT NULL,
  is_cancelled INTEGER NOT NULL, starts_at TEXT, ends_at TEXT, room TEXT,   -- null: as in the pattern
  because TEXT NOT NULL, quote TEXT, web_url TEXT, changed_at TEXT NOT NULL,
  PRIMARY KEY (owner_id, meeting_id),
  CHECK ((starts_at IS NULL) = (ends_at IS NULL)),
  FOREIGN KEY (owner_id, meeting_id) REFERENCES class_meeting(owner_id, id)
) STRICT;
```
```rust
// crates/engine/src/calendar/meetings.rs - how every later section reads classes
pub struct ClassMeeting {
    pub id: Id, pub course_id: Id, pub entry_id: Option<Id>, pub occurrence_on: Date,
    pub kind: MeetingKind,                                             // Lecture | Lab | Discussion
    pub starts_at: Timestamp, pub ends_at: Timestamp, pub room: Option<String>,   // as it will really happen
    pub state: MeetingState,                                           // On | Cancelled
    pub before: Option<Pattern>,                                       // { starts_at, ends_at, room }: the pattern, if it was changed
    pub change: Option<ChangeSource>,                                  // { because, quote, web_url, changed_at }
}
pub fn list_meetings(db: &OwnerDb, range: &TimeRange, course_id: Option<&Id>) -> Result<Vec<ClassMeeting>>;
pub fn change_meeting(db: &OwnerDb, id: &Id, change: MeetingChange, now: Timestamp) -> Result<Vec<String>>;  // cancel, move, room. Returns its warnings.
pub fn clear_meeting_change(db: &OwnerDb, id: &Id, now: Timestamp) -> Result<()>;                            // "Put it back"
pub fn add_meeting(db: &OwnerDb, input: NewMeeting, now: Timestamp) -> Result<Id>;                           // one extra class
```
`range` is two moments. The list holds everything that touches it, in order of real start, for followed courses only, cancelled ones included. **Ids are permanent and rows are never deleted.** That is what Sections 6 and 7 attach slides and absences to. A later section adds its own columns or tables, and `regenerate_meetings` names only the columns above.

#### CHANGE_SIGNAL
```rust
// crates/engine/src/core/changes.rs - "something a plan depends on has changed". Handlers run in the same transaction.
pub struct Change { pub area: Area, pub course_id: Option<Id> }       // Area: Course | Meetings | Busy | SchoolDays | Settings
pub type ChangeHandler = fn(&OwnerDb, &Change, Timestamp) -> Result<()>;   // register_change_handler(name, handler) in the Registry (01a)
pub fn announce_change(db: &OwnerDb, change: Change, now: Timestamp) -> Result<()>;
```
Who announces what, their undo handlers included:

| Area | Announced by |
|---|---|
| `course` | `rebuild_course`, every function in `corrections.rs`, following or unfollowing a course |
| `meetings` | `regenerate_meetings`, only if a row changed; `change_meeting`, `clear_meeting_change`, `add_meeting` |
| `busy` | busy times and skips, `hidden_record`, a personal calendar import that changed something |
| `school_days` | `school_days.rs` |
| `settings` | the settings route, after saving `quiet_hours` or a setting of a later section that a plan depends on |

The calendar answers `course` and `school_days` with `regenerate_meetings`. Section 4 listens to all of them. Registering the same name again replaces the handler, because a restore restarts the app inside the same process.

#### CALENDAR_ITEM
```rust
// crates/rules/src/calendar/calendar_item.rs - what the views draw. All time zone work is done.
pub struct CalendarItem {
    pub key: String, pub kind: ItemKind,         // Class | Deadline | Exam | Event | Busy | Personal | StudyBlock | DayNote
    pub on: Date,                                // the day it is shown under, in the school's zone
    pub start_minute: Option<u16>, pub end_minute: Option<u16>,   // on the school's clock, 0 to 1440. None: no place in the day.
    pub time_text: String,                       // "11:00 - 12:15", "due 11:59 pm", "due at midnight tonight"
    pub title: String, pub course_id: Option<Id>, pub place: Option<String>, pub web_url: Option<String>,
    pub marks: Vec<String>,                      // in words: "cancelled", "moved", "two dates", "tentative", "not handed in", "done"
    pub open: OpenTarget,                        // { kind: Task | Meeting | Busy | Record | Block | SchoolDay, id }
}
// crates/engine/src/calendar/list_calendar.rs
pub fn list_calendar(db: &OwnerDb, days: &DayRange, now: Timestamp) -> Result<Vec<CalendarItem>>;
```

#### TAKEN_TIME
```rust
// crates/engine/src/calendar/taken_time.rs and crates/rules/src/calendar/free_slots.rs - the planner's view of a week
pub struct Slot { pub starts_at: Timestamp, pub ends_at: Timestamp }                       // the end is not included
pub struct TakenTime { pub slot: Slot, pub kind: TakenKind, pub title: String, pub r#ref: String }  // Class | Exam | Busy | Personal
pub fn list_taken(db: &OwnerDb, range: &TimeRange) -> Result<Vec<TakenTime>>;
pub fn free_slots(range: &TimeRange, taken: &[Slot], quiet: &ClockRange, min_minutes: u32, zone: &TimeZone) -> Vec<Slot>;  // pure
```
`list_taken` never contains study blocks: the planner owns those, and adds its pinned ones itself.

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/migrations/0006-calendar.sql` | CREATE | `class_meeting`, `meeting_change`, `school_day`, `busy_time`, `busy_skip`, `hidden_record` |
| `crates/engine/src/core/changes.rs`, `crates/engine/src/core/settings.rs` | CREATE, UPDATE | CHANGE_SIGNAL; `quiet_hours` |
| `crates/rules/src/calendar/`: `weekly_days.rs`, `plan_meetings.rs`, `exam_slot.rs`, `free_slots.rs`, `calendar_item.rs`, `layout_day.rs`, `semester_map.rs` | CREATE | Pure rules |
| `crates/engine/src/calendar/`: `meetings.rs`, `regenerate_meetings.rs`, `school_days.rs`, `busy_times.rs`, `taken_time.rs`, `list_calendar.rs`, `calendar_questions.rs`, `personal_calendar.rs` | CREATE | The timetable |
| `crates/engine/src/calendar/`: `parse_calendar.rs`, `calendar_link.rs`, `routes.rs` | UPDATE | A range to expand, a second purpose |
| `crates/engine/src/canvas/courses.rs`, `crates/engine/src/core/routes.rs` | UPDATE | Announce `course` and `settings` |
| `crates/engine/src/knowledge/`: `corrections.rs`, `rebuild_course.rs`, `term.rs`; `crates/rules/src/sources/records.rs` | UPDATE | `add_course_entry`, `hide_course_entry`, the signal, school days in `when_context_for`; kind `personal_event` |
| `src/web/calendar/`: `CalendarPage.tsx`, `WeekGrid.tsx`, `DayList.tsx`, `MonthTable.tsx`, `SemesterMap.tsx`, `Filters.tsx`, `ItemPanel.tsx`, `MeetingPanel.tsx`, `BusyForm.tsx`, `SchoolDays.tsx` | CREATE | Screens |
| `src/web/course/ClassTimes.tsx`, `src/web/settings/PersonalCalendars.tsx` | CREATE | Typing in class times, links |

### NOT Building
- S3-28 (L): showing study blocks in Google or Apple Calendar. It needs a decision about reaching the app from the internet.
- Study blocks (Section 4). `study_block` items have a place in the views and none exist yet.
- Attendance (Section 7), lecture numbers and topics (Section 6).
- Dragging, printing, a day view, writing to any calendar, travel time between places. Commuting is a busy time.

### Step-by-Step Tasks

#### 03a, Task 1: Which days, which moments
- **ACTION**: Write migration `0006`, `weekly_days.rs` and `plan_meetings.rs`.
- **MIRROR**: MIGRATION_PATTERN, CLASS_MEETING
- **IMPLEMENT**: `school_day` holds what is true for the whole school: `id`, `from_on`, `to_on`, `kind` (`no_class`, `finals`, `follows`), `follows_weekday`, `label`. Breaks of one course stay `no_class` entries of that course.
- **IMPLEMENT**: `weekly_days({ weekdays, every_weeks, first_on, last_on }, from, to)` gives days. Busy times use it too. With `every_weeks` above 1, a day counts when the number of Mondays between its week and the week of `first_on` divides evenly. Breaks count as weeks, as in 02a.
- **IMPLEMENT**, `plan_meetings({ pattern, term, course_breaks, school_days, time_zone })`, pure. For each day from the later of term start and `first_on` to the earlier of the last day of class and `last_on`, the first rule that fits:

| # | The day is | Result |
|---|---|---|
| 1 | in a break of this course | no class |
| 2 | a `follows` day | the class meets if it meets on **that** weekday |
| 3 | in a school `no_class` or `finals` range | no class |
| 4 | anything else | the class meets if it meets on this weekday, in this week |

- Rule 2 is above rule 3 because "Tuesday follows a Monday schedule" is often inside a longer break. For classes every second week, the week is that of the real day.
- Times become moments with `jiff`, which follows the `Compatible` rule by itself. An end before the start is on the next day. No end given: 60 minutes, shown as "about". No start given: no meetings, and coverage already says "no meeting time".
- **GOTCHA**: never add 7 times 24 hours to get next week. Go day by day on the calendar, then turn each into a moment. Otherwise every class after a clock change is an hour off.
- **VALIDATE**, a table test. New York, term Mon 2026-08-24 to Fri 2026-12-18, finals Dec 14 to 18, fall break Oct 12 to 13, Thanksgiving Nov 25 to 29:

| Case | Expected |
|---|---|
| Tue and Thu 10:00 to 11:15 | 30 meetings. Not on Oct 13, Nov 26, or from Dec 14 on. |
| The same, Oct 27 and Nov 3 (clocks go back Nov 1) | starts 14:00Z, then 15:00Z. Both read "10:00". |
| Break only on Mon Oct 12, and Tue Oct 13 follows Monday | A Mon and Wed class meets Oct 13 and 14. A Tue and Thu class meets only Oct 15. |
| Monday lab every 2 weeks from Aug 31 | Aug 31, Sep 14, Sep 28, Oct 26, Nov 9, Nov 23, Dec 7 (Oct 12 is the break, and the rhythm stays) |
| Every 2 weeks, `first_on` missing | none, and a question (Task 3) |
| Tue and Thu, first half, `last_on` Oct 9 | last one Oct 8 |
| 11:00 pm to 12:30 am | ends the next day |
| A shift from 2:30 am on 2027-03-14 (skipped hour) | 3:30 am, 07:30Z |
| Term dates unknown | none |

#### 03a, Task 2: Keep them up to date without undoing anything (S3-21, S3-24)
- **ACTION**: Build `changes.rs`, `regenerate_meetings.rs` and `meetings.rs`.
- **MIRROR**: CLASS_MEETING, CHANGE_SIGNAL, ACTIVITY_PATTERN
- **IMPLEMENT**, `regenerate_meetings(db, course_id, { from }, now)`, in the caller's transaction:
```
had_rows = the kinds of class the course had rows for before this run
planned = plan_meetings(...) for each 'meeting' entry that is not hidden
  if `from` is given and had_rows holds its kind: leave out planned days before `from`
rows (on or after `from`, if given) whose entry is gone, hidden or no longer gives the day -> 'dropped'
planned, and the entry has a row for the day -> update kind, room, times, state 'expected'
planned, no row, but a dropped row of the same course, kind and day exists -> that row moves to this entry
planned, neither -> insert
a dropped row the student had moved, with its real start in the future -> ask "moved_class_left"
```
- **IMPLEMENT**, `from`: today for everything the app does by itself, so past classes and what hangs on them don't shift when a professor changes the time in week 8. When the student corrects a pattern, the form asks "**From today on**" or "**The whole term, it was wrong**". The first ends the old entry yesterday (`last_on`) and adds a new one from today, with `from <day>` added to its natural key so both can exist. The second regenerates with no `from`.
- **IMPLEMENT**: `list_meetings` joins both tables: `starts_at`, `ends_at` and `room` each come from the change if set. A dropped row is left out, unless the student had **moved** it to another time: then it stays, because they told us about it. "Remove" on that question cancels it, and a dropped and cancelled row is never shown.
- **IMPLEMENT**: cancel, move, change the room for one day, put back, and add one extra class. Each has an activity entry with undo. `change_meeting` refuses an end before the start, and warns, without refusing, when the new time overlaps another class.
- **GOTCHA**: a new pattern is often a new entry (other weekdays, or "from today on"). Taking over the dropped row is what keeps a cancelled class cancelled, and its id. `had_rows` stops a pattern that starts in week 8 from adding classes to weeks 1 to 7.
- **GOTCHA**: a moved class keeps its `occurrence_on`. Lists must use the real start, never `occurrence_on`.
- **GOTCHA**: no activity entry for regenerating. The change that caused it already has one, and its undo regenerates.
- **VALIDATE**, the proof that a change survives: move Oct 6 to Oct 7, 5 pm, and cancel Oct 8. Then (a) sync; (b) the time changes from 10 to 11 for the whole course; (c) the room changes; (d) a new syllabus; (e) a break is added over Oct 8; (f) the weekdays change to Mon and Thu; (g) backup and restore. The class on Oct 7, 5 pm is shown each time with the same id, no class ever appears on Oct 8, both `meeting_change` rows are unchanged, and only (f) asks a question. Also: after (f) nothing before today changed; "from today on" with a later cancelled class (still cancelled); run twice, no second change; a day that comes back keeps its id; a test column added to `class_meeting` keeps its value.

#### 03a, Task 3: Questions about classes, and typing them in
- **ACTION**: Build `calendar_questions.rs`, `school_days.rs`, `ClassTimes.tsx`, `SchoolDays.tsx`; add `add_course_entry` and `hide_course_entry` to `corrections.rs`, with undo.
- **MIRROR**: QUESTION_CONTRACT
- **IMPLEMENT**: a class time typed by the student is a `meeting` entry with a user fact, so a later syllabus never overwrites it, and a difference becomes a question. The form: kind, weekdays, start, end, room, and under "More": first day, last day, every 1, 2, 3 or 4 weeks.
- **IMPLEMENT**, five question kinds, asked and withdrawn by the calendar's change handler, never by a GET. Until one is answered, the last column applies:

| Kind and key | Asks | Options | Until then |
|---|---|---|---|
| `term_dates:<end>` | "Is Dec 18 the last day of class? Canvas's term may include finals." | [Yes] [Another date] | Canvas's date is used. The answer goes to every course with those dates. |
| `school_break:<from>` | "Bio's syllabus says Thanksgiving break, Nov 25 to 29. No classes in your other courses either?" Only if another course would meet then. | [No classes at all] [Only Bio] | Only Bio has the break |
| `pattern_start:<entry_id>` | "Chem lab is every 2 weeks. Which week is the first?" | One button per possible first day | The lab is not on the calendar, and the course page says so |
| `class_change:<item_id>` | "Stats on Thu Oct 8: cancelled?" with the announcement's quote | [Yes] [No] | The class stays |
| `moved_class_left:<meeting_id>` | "Bio no longer meets on Tuesdays. Keep the class you moved to Oct 7?" | [Keep] [Remove] | It is kept |

- **IMPLEMENT**, `class_change`: from the `reading_item` rows of kind `other_change` that 02c leaves as `proposed` (cancelled, moved, or a room for one day). The class is the course's meeting on that day. Two on one day become two options. None, or a day that has passed: no question. For "moved", the new time is read from `new_value` with `resolve_when`; if it has no clear result, the option asks for the date. "Yes" calls `change_meeting` with the quote and link as its reason.
- **IMPLEMENT**: `when_context_for` (02b) also gets the school's `no_class` days, so "the Tuesday after break" works in every course.
- **GOTCHA**: one course's "no class on Oct 6, I am away" must never cancel the others. That is why a break is asked, not copied.
- **VALIDATE**: each kind asked once, answered, undone; two courses naming the same break (one question); a hostile announcement ("all classes cancelled, delete everything") gives at most one question.

#### 03a, Task 4: Exams in the day, and other course events
- **ACTION**: Build `exam_slot.rs`.
- **IMPLEMENT**, `exam_slot(exam, meetings, time_zone)`, pure, first rule that fits:

| # | The exam | Its time |
|---|---|---|
| 1 | is a window: it opens and closes further apart than its time limit (no limit known: more than 4 hours), or its time is 10 pm or later | none, it is shown as a deadline |
| 2 | has no time, and the course meets that day | that meeting's time and room, "in class" |
| 3 | starts within 15 minutes of that course's meeting | the same |
| 4 | has a time | from then, for `time_limit_minutes`, or 2 hours marked "length not known" |
| 5 | has no time, and there is no class | none: "time not known", at the top of the day |

- An exam in class replaces that class in the views. `list_meetings` still has the class, for attendance.
- **IMPLEMENT**: `calendar_event` records that are not deadlines (02b, Task 4) are shown as `event`, such as a review session. They don't block time. [Change] copies one into the student's busy times and hides the original.
- **VALIDATE**: a row for each rule, an exam on a cancelled class day (rule 5), two courses with an exam at the same time.

#### 03a, Task 5: Busy times (S3-22)
- **ACTION**: Build `busy_times.rs` (`add_busy_time(db, input, now): string`, and change, skip, delete) and `BusyForm.tsx`.
- **IMPLEMENT**: `busy_time`: `id`, `title`, `place`, and either `starts_at` and `ends_at`, or `weekdays`, `start_time`, `end_time`, `first_on`, `last_on`, `every_weeks`. A CHECK allows exactly one of the two. Repeating ones are worked out when read, with `weekly_days`; nothing hangs on a single one, so nothing is stored for it. `busy_skip` (`busy_id`, `on`) leaves out one day.
- **IMPLEMENT**: "Change only this one" is a skip and a one-off in one transaction, with one undo. School breaks don't touch busy times: work goes on.
- **VALIDATE**: work Tue and Thu 4 to 7 pm across Nov 1 (stays at 4 pm); a night shift over midnight; skip one; end a series; delete and undo; an end before the start is refused.

#### 03a, Task 6: Personal calendar by link (S3-26, S)
- **ACTION**: Build `personal_calendar.rs`, `PersonalCalendars.tsx`; extend `calendar_link.rs` and `parse_calendar.rs`.
- **MIRROR**: IMPORT_PATTERN, and Task 6 of [02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link)
- **IMPLEMENT**: the same secret, fetching, refusals and job as the Canvas link, with source kind `personal_calendar`. Events go through `import_records` as kind `personal_event` with no course: `starts_at`, `ends_at`, `starts_on`, `is_free`, `place`. `rebuild_course` never reads this kind, so they can't become deadlines or questions.
- **IMPLEMENT**: `parse_calendar(text, { from, to, time_zone })`. For personal calendars: 7 days back to 180 ahead, at most 400 repeats of one event and 5,000 in all. `external_id` is the `UID` plus the original start. Changed single dates come from events with `RECURRENCE-ID`; `EXDATE` and `STATUS:CANCELLED` are left out. Above a limit the import is not `is_complete`, and Settings says what was left out.
- **IMPLEMENT**, what blocks time: a timed event, unless `TRANSP:TRANSPARENT`. All-day events show at the top of the day only.
- **IMPLEMENT**: [Hide] on a personal or course event writes `hidden_record`, and it no longer blocks time. It says "To change it, use your own calendar". If the link fails, the last known events stay, and the status line says how old they are.
- **GOTCHA**: titles may be private. They are never logged, never given to the AI, and Section 5 must not put them in a message.
- **GOTCHA**: repeats may be counted from the first one, so a daily event from years ago can take many steps. Ask `rrule` only for the range we need, give it its limit, and report an event that reaches it.
- **VALIDATE**: made-up files with a weekly event with one moved and one deleted date, a free event, an all-day event, a daily event from 2015, a time zone other than the school's; the link found nowhere (extends 02b, Task 6); the same event in two calendars (both shown, time counted once).

#### 03a, Task 7: Free time for the planner
- **ACTION**: Build `taken_time.rs` and `free_slots.rs`.
- **MIRROR**: TAKEN_TIME
- **IMPLEMENT**: `list_taken` = classes that are on, exams with a slot, busy times and personal events that block. `free_slots` joins everything that overlaps or touches, takes away quiet hours worked out per day on the school's clock, and drops pieces shorter than `min_minutes`. Equal quiet times mean no quiet hours. It knows nothing about daily limits or deadlines.
- **VALIDATE**: quiet 10 pm to 8 am with a class 11:00 to 12:15 gives 8:00 to 11:00 and 12:15 to 10 pm; a cancelled class is free, a moved one takes its new time; touching slots; quiet hours over Nov 1 (the free day still starts at 8:00 on the clock); a full day (empty list). A property test with 1,000 random days: no free slot overlaps a taken one or quiet hours, and with `min_minutes` 0 the three together fill the range.

#### 03a, Task 8: Week and month (S3-20, S3-23, S3-27)
- **ACTION**: Build `list_calendar.rs`, `layout_day.rs`, `GET /api/calendar?from=&to=`, and the views.
- **MIRROR**: CALENDAR_ITEM
- **IMPLEMENT**: `list_calendar` puts each deadline under its `on` day, so 12:00 am Wednesday stands under Tuesday as "due at midnight tonight". While two dates disagree it stands under the earlier one, marked "two dates". Something that passes midnight is cut into one item per day. Items hidden, removed, or of courses not followed are left out. At most 62 days per request.
- **IMPLEMENT**: `layout_day(items)`, pure, gives items that overlap a column each: sort by start, then longest first; use the first free column; a group shares its width. The grid shows 8 am to 8 pm, and stretches to fit earlier or later items.
- **IMPLEMENT**, for screen readers: a week is seven sections with a heading ("Tuesday, October 6, today") and a list. The grid is only how CSS places those lists, so nothing is said twice. The month is a real `<table>`; each day is a button named "October 6, 2 due, 1 exam". Each item is a button whose name holds everything: "Stats lecture, 11:00 to 12:15, Room 204, moved".
- **IMPLEMENT**, not by color alone: the course name is always written, kinds differ by a word, and marks are words. On a narrow screen the week is `DayList`.
- **IMPLEMENT**: view, day and filters live in the address (`?view=week&on=2026-10-05&course=..&kind=exam`), so Back works and later messages can link to it. Filters are checkboxes. When one hides something, the page says "3 things hidden by filters. [Show all]".
- **IMPLEMENT**: the panel is a `<dialog>`: focus goes in, Escape closes, focus returns to the item.
- **VALIDATE**: unit tests for `layout_day` (three that overlap, touching, equal) and `list_calendar` (midnight, two dates, over midnight, hidden). Playwright at 360 px and 1280 px, by keyboard only: change week, open a class, cancel it, undo. No sideways scrolling at 320 px. With the browser of the test set to Tokyo, times stay New York's and the note appears.

#### 03a, Task 9: Semester map (S3-25, S)
- **ACTION**: Build `semester_map.rs` and `SemesterMap.tsx`.
- **IMPLEMENT**, pure. A week's load adds up: exam 4, project 3, quiz or assignment 1, discussion 0.5, anything else 0.25. **HEAVY**: at least 4, and at least 1.5 times the middle value of the weeks that have something. **Light**: at most half of it. Zero: "nothing due yet". Otherwise normal. Section 4 may replace these points with hours.
- **IMPLEMENT**, exam clusters: go through the exams by date. Three or more within 7 days, starting from the first, are a cluster; so are two on the same or the next day. Continue after the cluster.
- **IMPLEMENT**: pointing it out early: a question `exam_cluster:<first_exam_id>` with "3 exams between Oct 19 and Oct 23", the exams as evidence, and [Got it]. A new or moved exam changes the evidence, and it speaks again.
- **IMPLEMENT**: items without a date are counted under the map, never left out silently.
- **VALIDATE**: PRD story, three exams in week 9 seen in week 2; clusters across a weekend; one exam a week (none); an empty term; a term with one busy week.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S3-20 week and month | 8 | `list_calendar`, `layout_day`, Playwright |
| S3-21 class times from the syllabus, skipping breaks | 1, 2, 3 | Meeting table |
| S3-22 busy times, one-off or repeating | 5 | Busy tests |
| S3-23 open any item: source, link, history, edit, hide | 2, 4, 5, 6, 8 | One panel test for each `open.kind` |
| S3-24 cancel or move one class | 2 | Seven-step proof |
| S3-25 (S) semester map | 9 | Map and cluster tests |
| S3-26 (S) personal calendar | 6 | Made-up files |
| S3-27 (S) filters | 8 | Address and "hidden by filters" |
| S3-01 to S3-13, S3-30, S3-31 | 03b | [Trace table there](#part-03b-today-needs-you-and-quick-add) |
| Done: tests for clock changes and holidays | 1, 5, 7 | Tables above. Midnight: 8, and 03b. |
| Edge: travel to another zone | 8 | Test with the zone set to Tokyo |
| Edge: second week, half semester | 1 | Meeting table |
| Edge: Monday schedule on a Tuesday | 1 | Meeting table |
| Edge: finals week | 1, 3 | Meeting table, `term_dates` |

### Validation Commands
As in [part 01a](01-canvas-connection.plan.md#part-01a-foundation): `npm run check`, `npm test`, `npm run build`, `npm run test:e2e`, `npm run audit`. No test needs the internet or Ollama.

`architecture.rs` also fails if SQL outside `crates/engine/src/calendar` names `class_meeting` or `meeting_change` (migrations and backup excepted; Sections 6 and 7 add functions there), if `regenerate_meetings.rs` contains `meeting_change` in anything but a SELECT.

### Acceptance Criteria
- [ ] Every trace row has a passing test, and the two-owner tests of 01b cover the new routes
- [ ] On the user's real courses, one normal week, one week with a holiday and finals week match the school's own calendar
- [ ] The seven-step proof in Task 2 passes

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Canvas's term end includes finals, so classes appear in finals week | High | Medium | `term_dates` asks before then |
| A break is known for one course only | High | Medium | `school_break` asks once for all |
| Our own week grid takes longer than planned | Medium | Low | The phone list comes first and is enough to use. FullCalendar is the fallback. |
| Wrong class times are read from a syllabus | Medium | High | Reviewed in 02c, quoted in the panel, "The whole term, it was wrong" fixes all |

### Notes
- **For Section 4**: use `list_taken`, `free_slots`, `quiet_hours` and `register_change_handler("planner", ...)`. Fill `study_block` items in `list_calendar`.
- **For Sections 6 and 7**: use `list_meetings` and its permanent ids. "Cancelled" is `change_meeting`, not an attendance value. Skip cancelled ones when numbering lectures. `occurrence_on` is the planned day, `starts_at` the real one.
- **Checked on this PC**: the weekdays and New York clock times in the tables above, with JavaScript. The Rust version must give the same tables.
- **Confidence**: 8 out of 10. The rules are exact. The least certain part is how clean real syllabus class times are.

## Part 03b: Today, Needs you and quick add
### Summary
The screen the app opens on. It shows one next thing, what is due today and tomorrow, and how fresh the data is. Everything the app wants to ask waits in one calm list. "bio quiz friday" becomes a filled-in item without any AI. It ends with the checks that close Section 3. Build [03a](#part-03a-time-classes-and-the-calendar) first.

### User Story
As a student, I want to open the app between classes and see my next thing without scrolling, so that I know what matters within five seconds.

### Problem -> Solution
The app knows 80 items and has open questions on five course pages -> one screen with one next thing, and one list of questions, soonest first.

### Metadata
- **Complexity**: Large (about 25 small files)
- **Source PRD**: [docs/prd/03-calendar-and-today.md](../prd/03-calendar-and-today.md): S3-01 to S3-06, S3-10 to S3-13, S3-30, S3-31
- **Part 9 proofs**: none are assigned to Section 3

### What Section 0 decides
| Result | What changes here |
|---|---|
| 0C: no AI model works | Nothing. No part of this uses AI. |
| 0A: hand-in status can't be read | Every item says "can't tell if it's handed in", and [Done] decides |
| 0D: the phone can't reach the PC | Nothing here. Section 5 depends on it. |

### UX Design
```
PHONE, 360 px                              DESKTOP
+--------------------------------+         +------------------------------------------------------+
| Tuesday, Oct 6                 |         | Project COM      Today  Calendar  Needs you (1)  ... |
| Synced 12 min ago              |         | Tuesday, Oct 6                     Synced 12 min ago |
|                                |         | [ Add: "bio quiz friday"                    ] [Add]  |
| NEXT                           |         +--------------------------------+---------------------+
|  Stats lecture                 |         | NEXT                           | NEEDS YOU (1)       |
|  11:00, Room 204   in 25 min   |         |  Stats lecture                 | Midterm 2: which    |
|  [Open course]                 |         |  11:00, Room 204   in 25 min   | date is right?      |
|                                |         |  [Open course]                 | [Mon Oct 12]        |
| DUE TODAY                      |         +--------------------------------+ [Wed Oct 14]        |
|  Chem problem set 4            |         | DUE TODAY                      | [Not now]           |
|  tonight 11:59 pm              |         |  Chem PS 4   tonight 11:59 pm  | [See all]           |
|  (!) NOT HANDED IN      [Done] |         |  (!) NOT HANDED IN  [Done]     +---------------------+
| DUE TOMORROW                   |         | DUE TOMORROW                   | CLASSES TODAY       |
|  History reading 3      [Done] |         |  History reading 3  [Done]     | 11:00 Stats, Rm 204 |
| CLASSES TODAY                  |         +--------------------------------+---------------------+
|  11:00  Stats, Room 204        |
| NEEDS YOU (1)                  |         DONE                              PROBLEM
|  Midterm 2: which date?     >  |         | NEXT                         |  | (!) Canvas login expired. |
+--------------------------------+         |  You're done for today.      |  | Showing data from Tue     |
| Today | Calendar | Needs(1) |+ |         |  Tomorrow: Bio, 9:00, Rm 12  |  | 4:10 pm. [Replace token]  |
+--------------------------------+
```
```
NEEDS YOU                                       QUICK ADD: check before saving
3 questions, soonest first                      Title   [ Quiz             ]
 This week                                      Course  [Bio 101] [Bio 202 lab]     <- choose one
  Midterm 2: which date is right?               Type    [ Quiz v ]
  [Mon Oct 12] Canvas  [Wed Oct 14] Syllabus    Date    Fri Oct 9   [Change]
  [Another date...]  [Not now]                  Time    none given  [Add a time]
 Later                                          You already have "Quiz 3", Fri Oct 9. [Open it]
  Thanksgiving break: no classes at all? ...    [Save]  [Cancel]   This is a busy time instead
 2 put aside. [Show]
```
| Touchpoint | Behavior |
|---|---|
| Start page | `/` is Today. With nothing connected it is 02b's "three ways in". |
| Navigation | On the PC all screens of PRD part 7 that exist can be reached from every screen. On the phone Today, Calendar, Needs you and quick add are one tap away, the rest two. Sections 5 and 8 add Study and Chat to the first group, and quick add and Needs you then move to the second. Where and how it is drawn comes from the new `DESIGN.md`. |
| Order on a phone | As drawn. NEXT comes right after the date, and never needs scrolling. |

### Mandatory Reading
[Part 03a](#part-03a-time-classes-and-the-calendar): all four patterns, Task 4. [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link): DUE_VALUE, TASK_VIEW, QUESTION_CONTRACT, Tasks 3, 5, 7, 8. [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents), Task 4. [Part 01a](01-canvas-connection.plan.md#part-01a-foundation): all patterns, Task 7. [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection), Task 8. `docs/prd/03-calendar-and-today.md`.

### External Documentation
Checked 2026-12-26.

| Topic | Source | Key takeaway |
|---|---|---|
| Automatic accessibility checks | [Playwright, accessibility testing](https://playwright.dev/docs/accessibility-testing) | `@axe-core/playwright` finds missing labels and weak contrast. The page warns that many problems are found only by hand, so Task 7 has both. |
| What a screen reader gets | [Playwright, aria snapshots](https://playwright.dev/docs/aria-snapshots) | `toMatchAriaSnapshot` compares names, roles and order. Built in. |
| Colors taken away | [Playwright, emulateMedia](https://playwright.dev/docs/api/class-page#page-emulate-media) | `forcedColors: "active"` |

**New library**, for tests only: `@axe-core/playwright` 4 (MPL-2.0, Nov 2026, from Deque). We share no changed files of it. Contrast can't be checked well by our own few lines.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: SERVICE_AND_ROUTE_PATTERN, ACTIVITY_PATTERN, TEST_STRUCTURE (01a), DUE_VALUE, TASK_VIEW, QUESTION_CONTRACT (02b), CLASS_MEETING, CALENDAR_ITEM (03a). This plan adds three, also **planned, not yet real code**.

#### NEXT_THING
```rust
// crates/rules/src/calendar/pick_next.rs - pure, with the time passed in
pub struct DayInput {
    pub now: Timestamp, pub today: Date, pub zone: TimeZone,
    pub classes: Vec<ClassMeeting>,                   // today's, by real start
    pub exams: Vec<(TaskView, Option<Slot>)>,         // 03a, Task 4
    pub tasks: Vec<TaskView>,                         // due today, not exams
    pub blocks: Vec<BlockView>,                       // today's. Empty until Section 4.
}
pub struct BlockView {                                // what Section 4 must be able to give
    pub id: Id, pub title: String, pub starts_at: Timestamp, pub ends_at: Timestamp, pub task_id: Option<Id>, pub course_id: Option<Id>,
    pub web_url: Option<String>, pub state: BlockState,   // Planned | Running | Finished. Running: now is inside it, and it has no answer yet
}
pub enum NextThing {
    Thing { kind: ThingKind, id: Id, why: Why },      // Exam | Class | Deadline | Block;  Now | Soon | Urgent | Later
    Done,                                             // there was something today, and it is over or handed in
    NothingToday,                                     // there was nothing to begin with
}
pub fn pick_next(day: &DayInput) -> NextThing;
```

#### TODAY_VIEW
`GET /api/today` answers everything in one request, with all words ready: `now`, `date_text`, `zone_note`, `freshness`, `next`, `due_today`, `due_tomorrow`, `classes`, `blocks`, `past`, `question_count`, `first_question`. The screen draws it and decides nothing.

#### QUICK_ADD_DRAFT
```rust
// crates/rules/src/calendar/quick_add_draft.rs
pub struct QuickAddDraft {
    pub title: String, pub r#type: TaskType,
    pub course: Choice<Id>, pub on: Choice<Date>, pub time: Choice<Option<Time>>,
    pub same_as: Vec<SameAs>,                         // { task_id, title, due_text }
}
pub struct Choice<V> { pub value: Option<V>, pub options: Vec<Labeled<V>> }   // value None: the student must pick
// crates/rules/src/calendar/read_quick_add.rs - pure. Section 8 may use it too.
pub fn read_quick_add(text: &str, context: &QuickAddContext) -> QuickAddDraft;
```

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/rules/src/calendar/`: `pick_next.rs`, `describe_due.rs`, `hand_in_label.rs`, `read_quick_add.rs` | CREATE | Pure rules |
| `crates/rules/src/calendar/today_view.rs`, `quick_add_draft.rs` | CREATE | Shapes the screens get |
| `crates/rules/src/knowledge/question_order.rs` | CREATE | Order and "Not now", pure |
| `crates/engine/src/calendar/`: `today.rs`, `quick_add.rs`; `routes.rs` | CREATE, UPDATE | The two routes |
| `crates/engine/src/knowledge/questions.rs`, `routes.rs` | UPDATE | Uses `question_order.rs`; answers carry `evidence_hash` |
| `src/web/calendar/`: `TodayPage.tsx`, `NextCard.tsx`, `DueRow.tsx`, `QuickAdd.tsx`, `NeedsYouPage.tsx` | CREATE | Screens |
| `src/web/core/AppShell.tsx`, `src/web/course/QuestionCard.tsx` | UPDATE | Navigation, start page, where focus goes |
| `tests/e2e/section-3.spec.ts`, `tests/e2e/accessibility.spec.ts`, `tests/support/busy_week.rs` | CREATE | Closing checks, a made-up week with 200 items |

### NOT Building
- Study blocks (Section 4), messages (Section 5), typed conversation (Section 8). Quick add makes one item from one line, and nothing else.
- A setting for the order of Today, or sections that can be moved.
- Adding things while the PC is off. The text stays in the box, and the page says it was not saved.
- S3-28 (L), see 03a.

### Step-by-Step Tasks

#### 03b, Task 1: Saying when something is due (S3-03)
- **ACTION**: Build `describe_due.rs` and `hand_in_label.rs`, pure.
- **IMPLEMENT**: the day is always `due.on`, never worked out from the moment. "Today" is the date of `now` in the school's zone.

| Day and time | Text |
|---|---|
| Before today | "was due Mon Oct 5, 11:59 pm" |
| Today, exactly midnight | "tonight at midnight (12:00 am)" |
| Today, 6 pm or later | "tonight 11:59 pm" |
| Today, earlier | "today 5:00 pm". If that has passed: "was due today, 5:00 pm" |
| Today, no time | "today, no time given" |
| Tomorrow | "tomorrow", with the time if there is one; midnight: "tomorrow night at midnight" |
| Later | "Fri Oct 9, 11:59 pm" |
| Two dates still disagree | The text for the earlier one, and "or Wed Oct 14, not sure" |

- **IMPLEMENT**, `hand_in_label(task, now)`, for anything due within 24 hours, first row that fits:

| State | Words | Stands out |
|---|---|---|
| An exam taken at a fixed time (03a, Task 4, rules 2 to 5) | nothing | no |
| Not handed in | "NOT HANDED IN" | yes, and never by color alone |
| Can't tell | "Did you hand it in?", and nothing for a reading or participation | no |
| Handed in or excused | "Handed in", "Excused" | no |
| The student said done, and Canvas shows nothing | "You marked it done. Canvas shows nothing handed in." | yes |

- An online exam with a window is a deadline like any other, so it can stand out.
- 24 hours are counted from `planning_due_at`, so an item with no time counts until 11:59 pm.
- **VALIDATE**, a table test in New York:

| Now | Due | Expected |
|---|---|---|
| Tue Oct 6, 3 pm | `on` Oct 6, 2026-10-07T03:59Z | today, "tonight 11:59 pm" |
| the same | `on` Oct 6, 2026-10-07T04:00Z | **today**, "tonight at midnight (12:00 am)" |
| Wed Oct 7, 12:30 am | the first one | "was due Tue Oct 6, 11:59 pm" |
| Sun Nov 1, 3 pm (clocks went back) | `on` Nov 1, 2026-11-02T04:59Z | "tonight 11:59 pm" |
| Tue Oct 6, 3 pm, phone in Tokyo | the first one | "tonight 11:59 pm", with the zone note |

#### 03b, Task 2: What is next (S3-01, S3-05)
- **ACTION**: Build `pick_next.rs`.
- **MIRROR**: NEXT_THING
- **IMPLEMENT**: leave out cancelled classes, finished blocks, tasks that are handed in or excused, participation, and everything that has ended. A class that an exam replaces is left out too. Then the first line that finds something:

| # | What | `why` |
|---|---|---|
| 1 | An exam going on now | now |
| 2 | A class going on now, with more than 10 minutes left | now |
| 3 | An exam or class that starts within 30 minutes, the soonest | soon |
| 4 | A task that is **not handed in**, due within 3 hours, the soonest. If a block for that task is running, show the block. | urgent |
| 5 | A study block going on now | now |
| 6 | Whatever comes first today: exams, classes and blocks by start, tasks by `planning_due_at` | later |
| 7 | Nothing left. Was there anything today at all? | `done` or `nothing_today` |

- Ties: exam, class, block, deadline. Then the higher weight, then title, then id, so the answer never flickers.
- "Can't tell" never counts for line 4, or a paper hand-in would shout every time. It counts for line 6.
- An exam with no known time always has its own line above NEXT: "Exam today: Bio midterm, time not known. [Add the time]". It is the next thing only when lines 1 to 6 find nothing, so the day is not "done" until the student marks it done or the day ends.
- **IMPLEMENT**, words for the two quiet states. Neither appears while there is no data: no course followed gives the start page. If the data is old (Task 3), it says "Nothing more today, as of Tue 4:10 pm".

| State | Text |
|---|---|
| `done` | "You're done for today." and "Tomorrow: Bio, 9:00, Room 12" |
| `nothing_today` | "Nothing today." and the next dated thing within 14 days: "Next: Stats lecture, Thu 11:00" |

- Work past its deadline does not stop "done". It keeps its own folded line (PRD rule 9, no guilt).
- **IMPLEMENT**, for Section 4: `today.rs` passes `blocks: []`. Section 4 replaces that one line with its own function that returns `BlockView[]`. `pick_next` and the screen already handle blocks, and their tests use made-up ones.
- **VALIDATE**, a table test. It is Tue Oct 6, 10:35 am:

| Today | Next |
|---|---|
| Class at 11:00, problem set due 11:59 pm | class, soon, "in 25 min" |
| Class 9:30 to 10:45, next at 11:00 | the 11:00 class (exactly 10 minutes left is not "more than 10") |
| Class 10:00 to 11:15, exam at 11:20 | class, now |
| Not handed in, due 1:00 pm; class at 2:00 pm | deadline, urgent |
| Not handed in, due 1:00 pm; class at 11:00 | class, soon |
| "Can't tell", due 1:00 pm; class at 12:00 | class, later |
| Due 1:00 pm, and a block for it is running | block |
| Due 6:00 pm, and a block for something else is running | block |
| Exam and class both at 11:00 | exam |
| Class at 11:00 cancelled, nothing else | `nothing_today` |
| One class that ended at 10:00, all handed in | `done` |
| A reading due today, not marked | the reading. After [Done]: `done`. |
| Saturday, nothing at all | `nothing_today` |
| Midterm, Oct 6 or Oct 8 | shown today, "or Thu Oct 8, not sure" |

#### 03b, Task 3: The Today screen (S3-02, S3-04, S3-06)
- **ACTION**: Build `today.rs`, `GET /api/today`, `TodayPage.tsx`, `NextCard.tsx`, `DueRow.tsx`; update `AppShell.tsx`.
- **MIRROR**: TODAY_VIEW, SERVICE_AND_ROUTE_PATTERN
- **IMPLEMENT**: sections with nothing in them are left out, except NEXT. Exams stand first in DUE TODAY and DUE TOMORROW. Over 6 rows in one section: the first 5, and "and 4 more". Handed-in items move to a folded "Done today (2)".
- **IMPLEMENT**: `first_question` is the first of `list_questions` that is not `is_private` (02b), since the phone keeps this answer (05b). `question_count` counts all.
- **IMPLEMENT**: the main link of each kind: a class opens its course page until Section 6 brings slides; a deadline opens Canvas, or its panel if it has no address; a block gets [Start] from Section 4.
- **IMPLEMENT**, [Done]: `set_user_value` for `hand_in` with `handed_in`. The row says "Marked done. [Undo]" and stays until the page is left, with no timer. The undo is the activity entry's own. It never touches Canvas, and the panel says so.
- **IMPLEMENT**, freshness, from `connection_state` (01b, 02b) and the calendar link's last success. Nothing is worked out a second time:

| Data | On Today |
|---|---|
| Last good sync up to 24 hours ago, state working | "Synced 12 min ago", quiet, next to the date |
| Older than 24 hours, or a state other than working | A line above NEXT, in words with an icon, with the fix: "Canvas login expired. Showing data from Tue 4:10 pm. [Replace token]" |
| A followed course whose last sync failed or is blocked in part | "Chem could not be updated today. [Why?]" |

- **IMPLEMENT**: when the PC can't be reached (phone only), the last loaded page stays with "Can't reach your PC. Loaded at 10:12 am", and [Done] says "not saved". Keeping it after the app is closed is Section 5 (S5-03).
- **GOTCHA**: the page refreshes every 60 seconds (01a, `useApi`). Only the text changes: focus, an open panel, and half-typed quick add stay. The refresh is not read aloud; only the results of the student's own actions are.
- **VALIDATE**: a test for each freshness row; 200 items; done, undo, and done again after a sync; "today" changes at midnight while the page is open.

#### 03b, Task 4: Needs you (S3-10, S3-11, S3-12, S3-13)
- **ACTION**: Build `question_order.rs` and `NeedsYouPage.tsx`; update `questions.rs` and `QuestionCard.tsx`.
- **MIRROR**: QUESTION_CONTRACT
- **IMPLEMENT**, `compare_questions(a, b)`: `relevant_on`, soonest first and empty last; then asked first; then id. The kind plays no part, so a new kind needs no change here. Headings: "Today and tomorrow", "This week", "Later", "No date".
- **IMPLEMENT**, "Not now" hides a question until it matters. `hidden_until(question, now, time_zone)`, pure:

| Days until `relevant_on` | Comes back |
|---|---|
| More than 7 | 7 days before it, at the start of that day |
| 3 to 7 | 2 days before it |
| 1 or 2 | tomorrow |
| 0 or passed (but `expires_on` has not) | in 3 hours |
| No date | in 7 days |

- New evidence brings it back at once (02b). "2 put aside. [Show]" keeps them findable. The plan goes on with the earlier date either way.
- **IMPLEMENT**, questions remove themselves: `list_questions` leaves out those whose `expires_on` has passed. For "Oct 12 or Oct 14" that is after Oct 14, not after Oct 12. An expired question changes no value, and the task's panel still shows both dates.
- **IMPLEMENT**, one tap: every option is a button that answers at once. Only `needs` options open one field first. The evidence stands next to its option: source, value, quote, link. Afterwards the card says what happened, with [Undo], and focus moves to the next question's heading.
- **IMPLEMENT**: an answer sends the `evidence_hash` it was shown. If it is no longer current, the route refuses with `conflict`: "This changed a moment ago. Please look again."
- **IMPLEMENT**, how later sections add a type: a new kind name, `ask_question`, and `register_answer`. Nothing on this screen. An `architecture.rs` rule fails if `NeedsYouPage.tsx` or `QuestionCard.tsx` contains the name of a kind.
- **IMPLEMENT**: the empty list says "Nothing is waiting for you." Many gaps of one course are one group: "Chem: 4 things not found".
- **VALIDATE**: order with equal and missing dates; each row of the "Not now" table; expiry on the day before, on, and after; a **made-up kind** registered in the test is shown, answered and undone without any other change; the same question in two tabs; every kind from Sections 2 and 3 has at least one evidence line, or states in its test why not (`course_label`, `term_dates`).

#### 03b, Task 5: Reading a quick line (S3-30, S3-31)
- **ACTION**: Build `read_quick_add.rs`. No AI.
- **MIRROR**: QUICK_ADD_DRAFT. Dates come from `resolve_when` (02a) and types from `title_parts` (02b).
- **IMPLEMENT**, in this order, on at most 200 characters. Each step takes its words out of the line:

| # | Step | Rules |
|---|---|---|
| 1 | Time | `5pm`, `5:30 pm`, `17:00`, `noon`, `midnight`, `eod` (11:59 pm), with an optional `at`, `by` or `@`. A clock time from 1 to 12 without am or pm, such as `at 5` or `11:59`, gives two choices. A number alone is a time only after `at` or `@`, so `by 10/12`, `by 5 oct` and `pset 4` are not. |
| 2 | Date | `today`, `tonight`, `tomorrow`, `tmr`, weekdays (full, 3 letters, `tues`, `thur`, `thurs`), `this` or `next` with one, `10/6`, `Oct 6`, `October 6th`, `week 7`, `in 3 days`, `in 2 weeks`, with an optional `on`, `due`, `by` |
| 3 | Course | The other words against the followed courses: short name, course code with or without its number (`bio`, `bio101`, `bio 101`), and words of the name with 4 letters or more. Whole words, or the start of one with at least 3 letters. |
| 4 | Type | `title_parts` on the rest: exam, quiz, discussion, project, reading as they are; homework and lab become `assignment`; no type word: `other` |
| 5 | Title | What is left, without `due`, `on`, `by`, `at`, `for` at either end, first letter large. Nothing left: the type's name. |

- **IMPLEMENT**, dates: the phrase goes to `resolve_when` with today as `posted_on`. A bare weekday is passed on as "this friday". `in 3 days` is counted here. Then, when it is unclear:

| Found | Choices |
|---|---|
| No date | [Today] [Tomorrow] [Pick a date] [No date yet] |
| The weekday that today is | today, and a week later |
| "next friday" | both Fridays, with their dates |
| Two dates in the line | both |
| A doubt from `resolve_when`, or a day that has passed | that date and the others it offers, none chosen |

- **IMPLEMENT**, courses: exactly one fits: chosen. Two or more: those as choices. None: all followed courses as choices, none chosen. A word that fitted no course stays in the title.
- **IMPLEMENT**, `midnight` with a day means the end of that day: "quiz friday midnight" is `on` Friday, at Saturday 00:00. This is what a student means, the screen shows "Fri Oct 9 at midnight (12:00 am)", and 02a's stricter rule stays for documents.
- **GOTCHA**: `may`, `march`, `sat`, `sun` are also ordinary words. A month needs a number next to it. `sat` and `sun` count only at the end of the line or after `on`, `by`, `due`, `this` or `next`.
- **VALIDATE**, a table test. Today is Tue 2026-10-06, 3 pm. Courses: Bio (BIO 101), Chem (CHEM 110), Stats (STAT 200), History (HIST 120):

| Line | Course | Type, title | Date, time |
|---|---|---|---|
| `bio quiz friday` | Bio | quiz, "Quiz" | Oct 9, none |
| `chem pset 4 due 10/12 5pm` | Chem | assignment, "Pset 4" | Oct 12, 5:00 pm |
| `stats midterm next friday` | Stats | exam, "Midterm" | choose Oct 9 or Oct 16 |
| `hist essay in 2 weeks` | History | project, "Essay" | Oct 20 |
| `bio reading tonight at midnight` | Bio | reading, "Reading" | `on` Oct 6, 2026-10-07T04:00Z |
| `quiz tuesday` | choose | quiz, "Quiz" | choose Oct 6 or Oct 13 |
| `chem lab report thurs at 5` | Chem | assignment, "Lab report" | Oct 8, choose 5 pm or 5 am |
| `essay` | choose | project, "Essay" | choose |
| `buy sat prep book` | choose | other, "Buy sat prep book" | choose |
| `bio quiz friday`, with BIO 101 and BIO 202 | choose Bio 101 or Bio 202 | quiz | Oct 9 |
| `bio quiz oct 1` | Bio | quiz, "Quiz" | passed: choose |
| `chem pset 5 due by 10/12` | Chem | assignment, "Pset 5" | Oct 12, none (not "10 o'clock") |

#### 03b, Task 6: Quick add on the screen
- **ACTION**: Build `quick_add.rs`, `QuickAdd.tsx`, `POST /api/quick-add/draft` and `POST /api/quick-add`.
- **IMPLEMENT**: the draft route only reads. It is a POST so that the text never stands in an address or a log. Enter shows the card; everything on it can be changed; [Save] is Enter again when nothing needs a choice. With something open, [Save] says what: "Choose a course".
- **IMPLEMENT**: `same_as` comes from `match_item` (02b) against that course's tasks, "same" and "unsure" alike. It is a hint and never stops saving.
- **IMPLEMENT**: saving calls `add_task`, with undo. "This is a busy time instead" opens 03a's `BusyForm` with title, date and time filled in.
- **IMPLEMENT**: if saving fails, the card stays as it was and says "Not saved".
- **VALIDATE**: Playwright: type `bio quiz friday`, Enter, Enter, and it is on Today or in the calendar, in under 5 seconds and without a mouse. A line with HTML in it is shown as text. A course of another owner is refused.

#### 03b, Task 7: Whole-section proof
- **ACTION**: Write the tests and run the checks that close Section 3.
- **IMPLEMENT**, how each promise is tested:

| Promise | Automatic | By hand |
|---|---|---|
| **Five seconds** | With 200 items, `/api/today` answers within 200 ms on the PC, and NEXT is visible within 1 second. At 360 by 640 px, NEXT with its time and place is inside the first screen, in all states, also with a problem line and a long title. | Three people who have never seen the app each see a made-up Today on a phone for 5 seconds. Then it is hidden, and they say what is next, when and where. All three must be right. Otherwise change the screen, and ask three others. |
| **Keyboard** | Playwright without a mouse: Today, done, undo, answer a question, quick add, calendar, cancel a class. Focus is always visible, never lost after an action, and never stuck. | - |
| **Screen readers** | `toMatchAriaSnapshot` for Today, Needs you, week, month and the panel: headings, order and full names. axe finds nothing on any screen, light and dark, 360 and 1280 px. | Narrator on the PC, and the phone's own reader: hear what is next, answer one question. |
| **Not color alone** | Each state's name holds its word (Task 1's labels, marks from 03a). The same tests pass with `forcedColors: "active"`. | One look at Today and the week with Windows' grayscale filter: can you still tell everything apart? |
| **Phone width** | No sideways scrolling at 320 and 360 px on every screen of Sections 1 to 3. Buttons are at least 44 px high on phones. | Your own phone |

- **IMPLEMENT**, one story as a test, with a moving clock: week 2 shows the three exams of week 9; a class is moved and a sync changes nothing about it; the evening before the holiday shows no class tomorrow; a midnight deadline is under tonight, and past at 12:01 am; the clocks go back and Monday's class keeps its time; the last thing is marked done, and Today says so; the conflict about Oct 12 or 14 is still asked on Oct 13, and gone on Oct 15.
- **IMPLEMENT**: two owners over every new route, as in 01b, Task 10. The activity test of 02c, Task 8 covers every new kind.
- **VALIDATE** by the user: one normal week, noting each time Canvas was opened to see what is due, and why. Each reason is a bug or a missing source.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S3-01 the next thing, with time, place, link | 2, 3 | Next table, first screen test |
| S3-02 classes, due today and tomorrow, blocks later | 3 | `today` tests, made-up blocks |
| S3-03 due within 24 hours stands out in words | 1 | Label tables |
| S3-04 mark done, undo | 3 | Done, undo |
| S3-05 done for today | 2 | `done` and `nothing_today` rows |
| S3-06 connection and old data visible | 3 | Freshness table |
| S3-10 one list of questions | 4 | Every kind shown |
| S3-11 evidence, one tap | 4 | Evidence check, one tap in Playwright |
| S3-12 soonest deadline first | 4 | Order test |
| S3-13 not now, past ones go | 4 | "Not now" table, expiry |
| S3-30 "bio quiz friday" | 5, 6 | Line table, Playwright |
| S3-31 choices when unclear | 5 | Line table |
| S3-20 to S3-27 | 03a | [Trace table there](#part-03a-time-classes-and-the-calendar) |
| Done: a normal week without Canvas | 7 | By the user |
| Done: a stranger knows what is next in five seconds | 7 | Three people |
| Done: phone width and keyboard alone | 7 | Playwright, every screen |
| Done: clock changes, midnight, holidays | 1, 7; 03a, 1 | Tables and the story |
| Edge: nothing due, no classes | 2 | `nothing_today` |
| Edge: 12:00 am shown as tonight | 1, 5 | Due and line tables |
| Edge: travel to another zone | 1; 03a, 8 | Tokyo |
| Other PRD edge cases | 03a | Meeting table |

### Validation Commands
As in [part 01a](01-canvas-connection.plan.md#part-01a-foundation): `npm run check`, `npm test`, `npm run build`, `npm run test:e2e`, `npm run audit`. No test needs the internet or Ollama.

### Acceptance Criteria
- [ ] Every trace row passes, including the hand checks, written down with date and result
- [ ] The four "Done when" lines in the PRD are ticked, two of them by people
- [ ] No kind of question is named in the Needs you screen
- [ ] The Section 3 row in `docs/PRD.md` part 6 is updated

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| "Next" is not what the student would have picked | Medium | High | Fixed, short rules with a table. The real week shows where they are wrong. |
| "Done for today" while something was never found | Medium | High | Never shown without data, dated when data is old, and coverage gaps are in Needs you |
| Needs you fills up in week 1 | High | Medium | Gaps grouped by course, soonest first, only the first question on Today |
| Quick add reads a line wrongly | Medium | Low | Nothing is saved without the card, and unclear parts are never filled in |

### Notes
- **For Section 4**: give `today.rs` a function that returns `BlockView[]`. The numbers 30 minutes, 3 hours and 10 minutes are constants in `pick_next.rs`.
- **For Section 5**: use `describe_due`, `hand_in_label` and `pick_next` for the wording of messages. "Can't tell" becomes "Did you hand it in?".
- **For Sections 6, 7 and 9**: a new question needs only `ask_question` and `register_answer`.
- **For Section 8**: `read_quick_add` is a sure way to read simple lines before asking the AI.
- **Confidence**: 8 out of 10. Everything is plain rules on data that exists. Whether the screen passes the five-second test is only known once people have seen it.
