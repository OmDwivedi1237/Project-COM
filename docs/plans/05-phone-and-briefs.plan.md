# Implementation plan: Section 5, Phone and briefs

The one plan for this section. It has 2 parts, built in this order. Finish one part, run its checks and commit before starting the next.

| Part | What works after it |
|---|---|
| [05a Messages](#part-05a-messages) | A few true messages a day on your phone |
| [05b The app on the phone](#part-05b-the-app-on-the-phone) | The app on your home screen, and a simple study screen |

Inside a part, "this plan" means that part, and "Task 3" means that part's Task 3. A task in another part is written with its label, such as "05a, Task 3".

## Needs the user

### For part 05a
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | Install the ntfy app on the phone and subscribe to the app's own topic (Task 8 shows how) | No messages until then. Everything else works. |
| 2 | Titles pass through ntfy.sh and Apple or Google **as readable text**. Course and assignment names are in them. | Yes, names only. Never grades, absences, rooms, or private events. A switch "No names in messages" writes "An assignment is due at 11:59 pm" instead. |
| 3 | Is a **cancelled** class today urgent, like a moved one? | Yes. The PRD names only "moved". |
| 4 | Messages in a day | 3, and up to 5 when something is urgent (PRD) |
| 5 | Morning brief and weekly plan | When quiet hours end (8 am), and Sunday 6 pm |

### For part 05b
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | **iPhone or Android?** | Both work. Where they differ, both ways are written here. |
| 2 | Put the app on the home screen, and keep Tailscale switched on (Task 1 has the steps) | Without Tailscale the phone sees only the last loaded Today |
| 3 | The PC's Tailscale name becomes public in a certificate list. Is there a real name in it? | Rename the PC in Tailscale before turning on HTTPS |
| 4 | **One week of real use**, one night of it with the PC off, and the three access checks (Task 6) | Section 5 stays open until they are done |
| 5 | If the campus network blocks Tailscale | The app opens on the phone over mobile data instead, and messages arrive either way. A rented server would mean a second version of the app, monthly cost and your data on a rented computer. Not planned. |

## Part 05a: Messages
### Summary
The app decides which few messages are worth sending, hands them to ntfy up to 48 hours ahead, and corrects them when something changes. One pure function decides, one outbox remembers, one sender talks to ntfy. This part ends with real messages on the phone and a history that says why each was sent. [05b](#part-05b-the-app-on-the-phone) adds the app on the phone, acting from it, and the study screen.

### User Story
As a student, I want a few short messages that are always true, so that I never learn to ignore them.

### Problem -> Solution
A plan nobody looks at does nothing, and a wrong or needless message gets all of them muted -> strict limits, wording that stays true, and each thing told once.

### Metadata
- **Complexity**: Large (about 25 small files)
- **Source PRD**: [docs/prd/05-phone-and-briefs.md](../prd/05-phone-and-briefs.md): S5-10 to S5-16, S5-20 to S5-26, S5-40 to S5-43
- **Needs first**: [04b](04-planner.plan.md#part-04b-living-with-the-plan)
- **Part 9 proofs**: none are assigned to Section 5. The sender is still replaceable (Task 4).

### What Section 0 decides
Test 0D has no results yet.

| Result of 0D | What changes here |
|---|---|
| 0D-1: a delayed message does not arrive within 5 minutes while the PC sleeps | ntfy is not good enough. On Android, first try its "instant delivery". Otherwise write another sender (Task 4). Rules, outbox and texts stay. |
| 0D-2: cancel or replace fails | `QUEUE_AHEAD` becomes 15 minutes for all kinds except the brief and the weekly plan, whose wording is always true. S5-40 is then only partly met, and Settings says so. |
| The 47-hour extra check fails | `QUEUE_AHEAD` becomes the longest time that worked |
| 0D-3, 0D-4 | Nothing here. See [05b](#part-05b-the-app-on-the-phone). |
| 0D-5: Windows does not sign in by itself after an update at night | After such a restart nothing new is planned or sent until you sign in. Queued messages still arrive, and the waiting "Canvas was last checked..." message says so. |
| 0D fails as a whole | 05a stays useful with whatever sender works. 05b is then not built, and you decide again. |

### UX Design
```
PHONE                                         SETTINGS, MESSAGES
 Tue Oct 6                                     Send messages to my phone      [on]
 2 classes, first 11:00 am. Chem problem       At most  [3] a day, 5 if urgent
 set 4 due 11:59 pm. 2 study blocks,           Morning brief      [on]   8:00 am
 1 h 45, first 12:15 pm.                       Weekly plan        [on]   Sun 6:00 pm
                                               Block starting     [on]
 Due 11:59 pm: Chem problem set 4              Not handed in      [on]
 At 7:30 pm Canvas showed nothing              Something changed  [on]
 handed in.                                    Connection         [on]
   [Open]  [Canvas]                            Opportunity        [on]
                                               No names in messages  [off]
 12:15 pm: History reading 3                   [Send a test]  [History]  [New topic]
 45 min.   [Study]  [Material]  [Later]
```
```
HISTORY                                                                     Tue Oct 6
 7:59 pm  Not handed in   "Due 11:59 pm: Chem problem set 4..."   Why: due in 4 h, Canvas showed nothing
 7:00 pm  Not sent        Block starting: History essay           Why: 3 messages is the limit you set
 2:20 pm  Changed         "History essay is now due Wed..."       Why: moved earlier, less than 48 h away
```
| Touchpoint | Behavior |
|---|---|
| Status line | "Messages are not going out since 2:10 pm" if ntfy could not be reached for 30 minutes |
| History | Sent, waiting, cancelled, not sent and "not sure it arrived", 30 days, each with its reason |

### Mandatory Reading
[Part 01a](01-canvas-connection.plan.md#part-01a-foundation): JOB_PATTERN, LOGGING_PATTERN, REPOSITORY_PATTERN, Task 4. [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection), Tasks 7, 8. [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link): TASK_VIEW, QUESTION_CONTRACT, Task 7. [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar): CLASS_MEETING, Task 4. [Part 03b](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add), Task 1. [Part 04a](04-planner.plan.md#part-04a-making-the-plan): STUDY_BLOCK. `docs/prd/05-phone-and-briefs.md`.

### External Documentation
Checked 2026-12-26. "Tried" means a throwaway call to ntfy.sh with a random topic and made-up text.

| Topic | Source | Key takeaway |
|---|---|---|
| Scheduling | [ntfy, publishing](https://docs.ntfy.sh/publish/) | From 10 seconds to 3 days ahead. Tried: 47 hours is accepted. |
| Replace and cancel | the same | A second message with the same `sequence_id` replaces one that is still waiting. `DELETE /<topic>/<sequence_id>` cancels it. Tried: both work. **After delivery**, a second one is an extra message. |
| Speed | Tried | ntfy stores messages in batches. A replacement sent at once after the first left **both** waiting. A few seconds later it worked. |
| Reading back | [ntfy, subscribe API](https://docs.ntfy.sh/subscribe/api/) | `GET /<topic>/json?poll=1&since=all&sched=1` lists delivered and waiting messages with their `sequence_id`. Tried: a new message shows up only after some seconds. Kept for 12 hours after delivery. |
| Limits | [ntfy, limits](https://docs.ntfy.sh/publish/#limitations) | 250 messages a day and 4,096 bytes each. **Counted for each internet address**, so other people on the same dorm network may use them up. |
| Privacy | [ntfy privacy](https://docs.ntfy.sh/privacy/) | Kept 12 hours, in backups up to 14 days. Full text goes through Google or Apple. Text in the body is not logged; topic names in addresses are, for up to 60 days. |
| Delays on Android | [ntfy, phone](https://docs.ntfy.sh/subscribe/phone/) | Without "instant delivery" messages can come minutes or hours late |
| iPhone | [Issue 1945](https://github.com/binwiederhier/ntfy/issues/1945), [issue 2379](https://github.com/binwiederhier/ntfy/issues/2379) | The iPhone app can't remove a delivered message. Cancelling may leave an empty row inside the ntfy app. **Confirm in 0D-2.** |

No new library: `reqwest` is there since 01b.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: REPOSITORY_PATTERN, JOB_PATTERN, LOGGING_PATTERN, SERVICE_AND_ROUTE_PATTERN, TEST_STRUCTURE (01a), QUESTION_CONTRACT (02b). This plan adds three, also **planned, not yet real code**.

#### MESSAGE_KIND
```rust
// crates/rules/src/notify/candidate.rs
pub enum UrgentCase { DueSoon, MovedEarlier, TodayMoved, CanvasStopped }   // the PRD's list. Nothing else is urgent.
pub struct Candidate {                    // "this could be told". Made fresh each minute from the current data.
    pub item: String,                     // "<what>@<version>": "hand_in:<task_id>@<due>", "block:<id>@<start>", "brief@<day>",
                                          // "canvas_silent@<day of the last good sync>". Each whole item is told once, ever.
    pub send_at: Timestamp, pub valid_until: Timestamp,   // never before, never after
    pub urgent: Option<UrgentCase>,
    pub form: Form,                       // Own message, or only a Line in the next brief
    pub line: Option<String>,             // the short form, at most 10 words. None: if there is no room, it is not told.
    pub goes_to: &'static str,            // which kind takes the line. Usually "brief".
    pub data: serde_json::Value,          // for write(), read into the kind's own struct
}
pub struct MessageText { pub title: String, pub body: String, pub path: String, pub canvas_url: Option<String>, pub as_of: Option<Timestamp> }
// crates/engine/src/notify/message_kinds.rs - a later section adds a kind to the Registry (01a). Rules and outbox are never edited.
pub struct MessageKind {
    pub kind: &'static str, pub label: &'static str,   // label is shown in Settings and history
    pub rank: u8,                         // the lower one goes first when there is not room for all
    pub combines: bool,                   // several within 2 hours become one message
    pub takes_lines: bool,                // the morning brief and the weekly plan
    pub max_words: usize,                 // title and body together
    pub collect: fn(&OwnerDb, now: Timestamp, until: Timestamp) -> Result<Vec<Candidate>>,   // reads only
    pub write: fn(told: &[Candidate], lines: &[String], context: &WriteContext) -> Result<MessageText>,  // { send_at, hide_names }
    pub why: fn(told: &[Candidate]) -> String,   // for the history
}
// registry.register_message_kind(kind): the same name again replaces it
```

#### DECIDE_MESSAGES
```rust
// crates/rules/src/notify/decide_messages.rs - pure. No clock, no database, no kind is named in it.
pub struct DecideInput {
    pub now: Timestamp, pub until: Timestamp,          // until = now + QUEUE_AHEAD (48 hours)
    pub open: Vec<TimeRange>,                          // the hours outside quiet hours, for the next days
    pub days: Vec<SchoolDay>,                          // { on, from, to }: the school's days, so a limit follows a clock change
    pub candidates: Vec<RankedCandidate>,              // a Candidate with its kind, rank, combines and takes_lines
    pub past: Vec<Told>,                               // { items, at, is_urgent }: sent, unsure, or too late to stop
    pub limits: Limits,                                // { normal, most }
}
pub struct Decision {
    pub messages: Vec<PlannedMessage>,                 // { kind, send_at, is_urgent, items, line_items }
    pub not_sent: Vec<NotSent>,                        // { item, why: Limit | QuietHours | TooLate }
}
pub fn decide_messages(input: &DecideInput) -> Decision;
```

#### SENDER
```rust
// crates/engine/src/notify/sender.rs - the only thing that knows how messages travel. ntfy_sender.rs is the first one.
#[async_trait]
pub trait Sender: Send + Sync {
    async fn put(&self, message: &OutMessage) -> SendResult;   // same id: replaces a waiting one
    async fn cancel(&self, id: &str) -> SendResult;
    async fn look_up(&self) -> Option<HashMap<String, KnownMessage>>;   // { state: Waiting | Delivered | Cancelled, body, at }. None: no answer
}
pub struct OutMessage { pub id: String, pub send_at: Option<Timestamp>, pub title: String, pub body: String, pub link: String,
    pub buttons: Vec<LabeledLink>, pub is_urgent: bool }
pub enum SendResult { Accepted, Refused, NotReached, Unknown }   // Unknown: it may or may not have arrived
```

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/migrations/0009-notifications.sql` | CREATE | `notification`, `notification_item`, `seen_task`, `task_change` |
| `crates/rules/src/notify/`: `candidate.rs`, `decide_messages.rs`, `outbox_step.rs`, `fit_words.rs` | CREATE | Pure rules |
| `crates/engine/src/notify/`: `message_kinds.rs`, `outbox.rs`, `notify_job.rs`, `sender.rs`, `ntfy_sender.rs`, `task_changes.rs`, `ignored_kinds.rs`, `routes.rs` | CREATE | Behavior |
| `crates/engine/src/notify/kinds/`: `brief.rs`, `weekly.rs`, `block_start.rs`, `hand_in.rs`, `changed.rs`, `connection.rs`, `chance.rs` | CREATE | One small file for each kind |
| `crates/engine/src/core/settings.rs`, `src/web/core/StatusLine.tsx` | UPDATE | `send_messages`, `messages_per_day` (1 to 5, default 3; `most` is always 5), `weekly_plan_at`, `message_kinds`, `hide_names`; "not going out" |
| `src/web/notify/`: `MessageSettings.tsx`, `MessageHistory.tsx` | CREATE | Screens |
| `tests/support/fake_ntfy.rs`, `tests/engine/notify/`, `tests/rules/notify/` | CREATE | A fake with the behavior tried above |

### NOT Building
- Buttons that change something without opening the app. [05b](#part-05b-the-app-on-the-phone), "Why no button acts by itself", says why.
- Our own ntfy server, an ntfy account, email or SMS, a second sender, web push.
- Messages for a new assignment. It is in the next brief if it is due that day, and in Activity.
- Answering a message by typing (Section 8), missed classes (7), grades (9), reviews (10), operator alerts (11).

### Step-by-Step Tasks

#### 05a, Task 1: Tables and settings (S5-43)
- **ACTION**: Write migration `0009` and the settings.
- **MIRROR**: MIGRATION_PATTERN, REPOSITORY_PATTERN
- **IMPLEMENT**: `notification`: `id`, `kind`, `state`, `send_at`, `is_urgent`, `title`, `text`, `path`, `canvas_url`, `reason`, `sequence_id` (random, made once, never reused), `version`, `confirmed` (JSON: text, time and items that ntfy certainly accepted last), `as_of`, `tried_at`, `sent_at`, `opened_at`, `is_test`, `problem`, `created_at`.
- **IMPLEMENT**: `notification_item`: `notification_id`, `item`, with `UNIQUE (owner_id, item)`. **The database itself refuses to tell a thing twice.** When a message has become `cancelled`, its item rows are deleted, so the thing can be told later. `cancelling` still holds them.
- **IMPLEMENT**: `seen_task` and `task_change` are described in Task 6.
- **VALIDATE**: the same item in two messages is refused; after a cancel it is allowed; the table scan of 01a passes.

#### 05a, Task 2: What to send (S5-20, S5-21, S5-22)
- **ACTION**: Build `decide_messages.rs`.
- **MIRROR**: DECIDE_MESSAGES
- **IMPLEMENT**, in this order:

| Step | Rule |
|---|---|
| 1. Told already | Leave out every candidate whose `item` is in `past` |
| 2. When | The later of `send_at` and `now`, moved to the end of quiet hours if it falls inside them. Later than `valid_until`: not sent (`too_late`, or `quiet_hours` if only the move made it late). Later than `until`: wait, say nothing. |
| 3. Combine | Same kind, `combines`, both urgent or both not, same day, within 2 hours of the first: one message at the time of the first |
| 4. Urgent places | For each day: `most` minus everything in `past` of that day. Urgent messages take places by rank, then time, then item. |
| 5. Normal places | At most `normal` minus the normal ones in `past`, and never more than what is left of `most`. Same order. |
| 6. No room | A candidate with a `line` joins the next brief that is sent before its `valid_until`. One without is `limit`. |
| 7. Lines | `form: "line"` goes to the next brief after `send_at`. No brief in time: it is not told, and Activity has it. |

- **What the numbers mean**: a day never has more than 3 normal messages, nor more than 5 in all. Four urgent ones and 1 normal one are allowed, 4 normal ones never are.
- **IMPLEMENT**: "the next brief" is the next message that will be sent, whose kind has `takes_lines` and is the one in `goes_to`. The default is filled in by `message_kinds.rs`, so the rules name no kind.
- **Worked example.** Tuesday, quiet from 10 pm to 8 am, limit 3 and 5. It was tried with a throwaway JavaScript version of these steps:

| Now | Known | Decided for Tuesday |
|---|---|---|
| 7:55 am | Brief; Canvas token ends in 3 days (rank 50); blocks at 12:15 and 7:00 pm (rank 60); quiz 3 opens at noon (rank 70); Chem due 11:59 pm, not handed in (urgent) | 8:00 brief, 9:00 token, 12:15 block, 7:59 pm Chem. The 7 pm block is `limit`. The quiz becomes a line in Wednesday's brief. |
| 2:11 pm | The essay moved from Friday to Wednesday (urgent) | 2:20 changed, 7:59 pm Chem. 3 normal and 2 urgent make 5. |
| 5:00 pm | Canvas refuses the login (urgent, rank 30) | One place is left, and Chem (rank 10) keeps it. The connection is the first line in Wednesday's brief, and is on every screen now. |

- **GOTCHA**: a message that is waiting at ntfy and can't be stopped any more counts as `past`.
- **GOTCHA**: with the limit at 3, a normal message may lose its place when a more important one enters the 48 hours. It is then cancelled. That is meant.
- **VALIDATE**: the example; a table test for each step; a clock-change day; and generated weeks, as in 04a, Task 6: random candidates come and go for six days, and after each minute no limit is broken, nothing is planned in quiet hours, nothing is told twice, and the same input gives the same answer.

#### 05a, Task 3: The outbox (S5-40, S5-41, S5-42)
- **ACTION**: Build `outbox_step.rs` (pure: rows, decision and what ntfy listed in; next states and calls out), `outbox.rs` and `notify_job.rs`.
- **MIRROR**: JOB_PATTERN
- **IMPLEMENT**, the states:

| State | Meaning | Next |
|---|---|---|
| `sending` | Written **before** the call. Seen at the start of a run, it means the app died in between. | Treated as `unknown` |
| `queued` | ntfy accepted it, its time has not come | `sent` when its time has passed |
| `unknown` | No clear answer | Look it up at ntfy |
| `cancelling` | Wanted gone, not confirmed | `cancelled`, or `sent` if ntfy says it was delivered |
| `sent`, `cancelled`, `not_sent` | Finished | - |
| `unsure` | More than 11 hours old and never cleared up | Finished. **Counts as told.** |

- **IMPLEMENT**, one run each minute, in this order:
```
1 settle    queued and its time has passed -> sent
            sending, unknown, cancelling   -> one look_up() for all of them, not in the minute of their own call:
              delivered -> sent, with the items of the text that really went out (confirmed, or the current one)
              waiting with our text and time -> queued.   waiting with an older one -> put again
              not listed -> put again if still valid, or cancelled if we wanted it gone
              no answer from ntfy -> leave it, try next minute
2 decide    collect all kinds that are switched on -> decide_messages
3 match     a decided message and a live row that share an item are the same message: keep its sequence_id.
            Then, among those left over, the ones that share the part before "@": a moved block replaces its message.
4 act       new -> put.  text or time differs -> put with the same id.  live row without a match -> cancel
            each: save the state "sending" and version + 1, call ntfy, save the answer. At most one call per row and run.
```
- **IMPLEMENT**, two fixed times. `LOCK` is 2 minutes: nothing due within 2 minutes is replaced or cancelled, because a replacement that crosses the delivery arrives as a second message. The minute between two runs also keeps clear of ntfy's batches.
- **IMPLEMENT**, when a text is replaced: when its facts changed; when its "as of" time is more than 6 hours older than it could be; and once in the last 15 minutes before it is due. Not after every sync, since each call counts against 250 a day.
- **IMPLEMENT**, after waking or starting: do step 1, then wait until the first sync has finished, at most 10 minutes. **First look, then speak.** Then only things that are still valid are sent. Five days asleep: everything old is past `valid_until`, so nothing old goes out.
- **IMPLEMENT**, failures: after `not_reached` the row is `unknown` too, since an older version may still wait at ntfy. It is tried again after 1, 2, 5 and then every 10 minutes while valid. `refused` (another 4xx) is a bug: shown in Settings, not repeated.
- **IMPLEMENT**: after a start, waiting messages in our topic that no row knows are cancelled. **After a restore** the topic is still in Windows' store, but the outbox is as old as the backup. So everything with a `send_at` before `restored_at` (01a, Task 10) is written down as told and not sent. Every live row becomes `unknown`, so step 1 looks it up at ntfy and puts it again if it is gone. What the first sync after the restore finds new counts as told: `seen_task` is only filled (later also `has_score`, 09b), and candidates made from that sync are written down without sending. A missing message is better than a double one, and the app shows the thing anyway. After making a new topic, only things from then on are sent.

**What is promised, and what is not:**

| Promise | How sure |
|---|---|
| The app never decides to tell the same thing twice | Certain: a database rule |
| A restart, a sleep or a lost answer does not send twice | Tried with a throwaway JavaScript version against a made-up ntfy, 5,500 times 6 days in each setting. PC always on, or asleep for up to 2.6 days: no message twice, no limit or quiet hour broken. With 6% of calls without an answer, 1% crashes in the middle of a send, and hours offline: the same, and about 1 thing in 7 weeks ended as "not sure", without arriving. Only with **40%** of calls unanswered did 2 doubles and 3 days over the limit appear. |
| It arrives exactly once on the phone | **Can't be promised.** ntfy, Apple or Google may delay or lose a message, and nobody tells us. History says "handed to ntfy", never "read". |
| A message is withdrawn when it is no longer true | Only while the PC is on and ntfy can be reached, until 2 minutes before its time. So the wording must stay true by itself (Task 5). |
| If it is not clear whether an old one arrived | It is not sent again. A missing message is better than a double one, and the app shows the thing anyway. |

- **VALIDATE**: every row of the states table with the fake; the app is stopped before and after each call; the answer is lost; ntfy is away for an hour; a block moves, moves back, is done early (its message is cancelled); 5 days asleep; and the simulation from the promises table as a test: 300 runs in each setting but the last. The real ntfy also needs a moment to store a message, which the made-up one of the throwaway version did not copy. The fake of Task 4 does. A restore on the same PC, with a reminder and a moved date told after the backup, one message still waiting, and one cancelled at ntfy since: nothing is told twice, and the cancelled one is put again if it is still valid.

#### 05a, Task 4: The ntfy sender (S5-40, S5-42)
- **ACTION**: Build `sender.rs`, `ntfy_sender.rs` and the fake.
- **MIRROR**: SENDER, LOGGING_PATTERN
- **IMPLEMENT**: the topic is 32 random hex characters (`Uuid::new_v4().simple()`, 122 random bits), kept with `save_secret`. Publishing is a JSON `POST` to the server's root, so the topic and text are in the body, not in the address: `topic`, `title`, `message`, `delay` (seconds since 1970; left out for "now"), `sequence_id`, `click`, `actions` (only `view`), `priority` 4 if urgent, else 3. Timeout 10 seconds.
- **IMPLEMENT**, results: 2xx is `accepted`; no connection could be made, or 429, is `not_reached`; another 4xx is `refused`; a timeout, a broken connection or 5xx is `unknown`.
- **GOTCHA**: the topic is a password. The log gets the step and the status only. Errors from `reqwest` can contain the address, so they are scrubbed (01a).
- **GOTCHA**: count our own calls. Over 150 in a day: only new messages and cancels, no refreshed texts. Settings shows the number.
- **VALIDATE**: the fake repeats what was tried: batches (a second put within 3 seconds leaves both), replacing, the list with a delay, 12 hours of memory, 429. A search of logs, database, backup and answers for the topic finds nothing. `architecture.rs`: only `ntfy_sender.rs` contains "ntfy.sh".

#### 05a, Task 5: Texts that stay true (S5-10 to S5-13, S5-15, S5-23, S5-25)
- **ACTION**: Build `fit_words.rs` and the kinds `brief`, `weekly`, `block-start`, `hand-in`, `connection`.
- **MIRROR**: MESSAGE_KIND
- **The rule for every text**: it may wait 48 hours while the PC is off, so it says only what stays true. A clock time, never "in 4 hours". What Canvas showed always comes with when it was checked. Never "you have not".
- **IMPLEMENT**, `{...}` is filled in, and pieces in [ ] appear only if they apply:

| Kind, rank, words | When | Text | Safe with the PC off? |
|---|---|---|---|
| `hand_in`, 10, 30 | See below. Until the deadline. | Title "Due {11:59 pm}: {Chem problem set 4}". "At {7:30 pm} Canvas showed nothing handed in." [several: "Also due: {Stats quiz}, {11:59 pm}."] | Yes: it says when it was checked |
| the same, can't tell | the same | "Did you hand it in? Canvas can't show it." | Yes |
| `brief`, 15, 39 | End of quiet hours, until noon. Takes lines. | Below | Yes: a plan and deadlines, with "As of" when old |
| `weekly`, 18, 39 | `weekly_plan_at`, until 10 pm | "Your week: {11 h}, most on {Wednesday}. Everything fits." or "{1 h 30} does not fit." | Yes, with "As of" when old |
| `connection`, 30 urgent, 50 normal; 25 | Below | Below | Yes |
| `block_start`, 60, 25 | The block's start, for 15 minutes | Title "{12:15 pm}: {Bio catch-up}". "{Purpose}. {60} min." | Yes, as a plan. Finished on the phone with the PC off can't be known, and nothing can be saved then either. |

- **IMPLEMENT**, `hand_in`: tasks with `hand_in.state` `not_handed_in` or `cannot_tell`, also those with `is_work_done` (04a), since finished is not handed in; no exams at a fixed time, readings or participation (03b's `hand_in_label` decides that already). `send_at` is 4 hours before `planning_due_at`. **If that is in quiet hours: 1 hour before they start.** It is `due_soon` if Canvas says not handed in and at most 6 hours are left at `send_at`. "Can't tell" is never urgent. Two tasks may be joined later (02b): if the same deadline was already told under an id in `joined_task_ids`, `collect` leaves it out.

| Due (quiet 10 pm to 8 am) | Sent | Urgent |
|---|---|---|
| Tue 11:59 pm | Tue 7:59 pm | yes, 4 h |
| Wed 2:00 am | Tue 9:00 pm (10 pm is quiet) | yes, 5 h |
| Wed 9:00 am | Tue 9:00 pm (5 am is quiet) | no, 12 h. Rank 10 gives it the first normal place. |
| Wed 12:00 pm | Wed 8:00 am | yes, 4 h |
| First seen Tue 11:00 pm, due Wed 1:00 am | not sent (`quiet_hours`) | It is on Today |

- **IMPLEMENT**, `brief`: pieces in this order, each added only if the whole stays within 39 words (PRD: under 40): exams today; "{2} classes, first {11:00 am}."; up to 2 things due today that are not handed in (`is_work_done` alone doesn't count), then "{2} more due."; "{2} study blocks, {1 h 45}, first {12:15 pm}."; up to 3 lines, then "{4} more changes in the app.". Titles are cut after 6 words. An empty day without lines sends nothing.
- **IMPLEMENT**, "As of {Mon 6:10 pm}:" stands first when the last good sync will be more than 12 hours old at `send_at`. With the PC on, the next sync takes it away.
- **IMPLEMENT**, `connection`, from `read_canvas_info` and `find_reminder` (01b), never worked out again:

| Case | Text | Urgent |
|---|---|---|
| `expired` | "Canvas no longer accepts the login. Dates may be old. Make a new token in the app on your PC." Once for each time it stops. | `canvas_stopped` |
| `blocked` | "Your school blocks the app's access to Canvas. Dates may be old. Tap to see what still works." Once for each time it stops. | `canvas_stopped` |
| No good sync for 24 hours | "Canvas was last checked {Tue 6:10 pm}. Is your PC on?" `send_at` is the last good sync plus 24 hours, rounded up to the next full 6 hours. It always waits at ntfy, and every sync pushes it on. **So it also arrives when the PC is off**, which no program on the PC could do. | `canvas_stopped` |
| `find_reminder`: 7, 3, 1 days | "Your Canvas token ends {Fri Oct 9}. Making a new one in the app on your PC takes 2 minutes." | no |

- **IMPLEMENT**, `not_connected` by choice: only the 24-hour case, with the calendar link's last success.
- **GOTCHA**: no text may contain a grade, points, a percentage, an absence count, a room, a professor's name, or a title of a personal event or busy time (03a). `write` gets only what `collect` put in `data`.
- **VALIDATE**: each text and each table row, at its word limit with very long titles; `hide_names`; handed in between queueing and sending (cancelled); the test "nothing private": a database full of marked grades, absences, rooms, personal events and secrets, all registered kinds, and no mark in any text. Later kinds are covered by it by themselves.

#### 05a, Task 6: Something changed (S5-14, S5-22)
- **ACTION**: Build `task_changes.rs` and the kind `changed` (rank 20, 30 words, combines).
- **IMPLEMENT**, where changes come from. Not from the sync, because a date can also change through a question or the calendar link:

| Source | What is told |
|---|---|
| `seen_task` holds the due date, `covers` and `place` as last seen, for each task. The job compares them with `list_tasks` each minute and writes a `task_change` for each difference. A task seen for the first time writes none. | "{History essay} is now due {Wed 11:59 pm}, before {Fri}." "{Bio midterm}: what it covers has changed." "{Bio midterm}: the room has changed. Tap to see it." |
| Open questions of kinds `source_changed`, `accept_change`, `conflict`, `class_change` | "{History essay} may have moved. Tap to confirm." |

- Values the student set are never told: `due.status` is `user`, or the change to a class is their own.
- **IMPLEMENT**, how it is told. `send_at` is 10 minutes after the change was seen, so a whole sync lands in one message. The first row that fits counts, and an open question about a change counts like the change itself:

| Change | Form |
|---|---|
| Deadline moved earlier, and now within 48 hours | Own, urgent `moved_earlier` |
| An exam that was or is today; a `class_change` question about a class today | Own, urgent `today_moved` |
| A question about something within 3 days, or what an exam within 7 days covers, or its room | Own, normal, with a `line` |
| Everything else | A line in the next brief |

- **IMPLEMENT**, more than 2 changes in one message: "20 dates changed in Bio. The first: {Quiz 3}, now {Thu}." The path is then Activity.
- **IMPLEMENT**, still true: a change whose new value is no longer the current one, whose task is hidden, handed in or past, or whose question was answered, makes no candidate. If it moved back, nothing is told.
- **VALIDATE**: 20 dates in one sync (one message); 20 dates in two syncs 30 minutes apart (one message, or a second one that names only the new ones); moved and moved back within 10 minutes (nothing); the student's own change (nothing); each row above; the first sync of a course (nothing).

#### 05a, Task 7: Opportunities, and kinds nobody reads (S5-16, S5-26, both S)
- **ACTION**: Build the kind `chance` (rank 70, 20 words) and `ignored_kinds.rs`.
- **IMPLEMENT**: a quiz whose `opens_at` comes: own message with a `line`, until it closes or for 24 hours. "{Quiz 3} is open until {Thu 11:59 pm}." Office hours: a `person` entry whose `office_hours` name today's weekday (whole words and usual short forms, in code), and an exam in that course within 7 days: only a line, "Bio office hours today: {Tue 2-4}. Exam {Fri}." The hours are quoted as written, never interpreted.
- **IMPLEMENT**, ignored: every link carries the message's id, and the page reports the opening with a POST (05b, Task 3). If at least 4 messages of a kind were sent in 14 days and none was opened, ask one question `ignored_kind:<kind>`: "You opened none of the 6 'Block starting' messages in two weeks. Keep them?" [Keep] [Turn off]. Not again for 60 days.
- **GOTCHA**: reading a message on the lock screen is not an opening, and we can't see it. That is why it asks and never turns anything off.
- **VALIDATE**: opens and closes within quiet hours; "Tues" and "by appointment"; 3 messages (no question), 4 with one opened (no question); undo of [Turn off].

#### 05a, Task 8: Settings, history and the first message
- **ACTION**: Build the routes and both screens.
- **IMPLEMENT**, setting up: [Set up] makes the topic and shows it, with [Copy] and these steps: install ntfy from the phone's store, add a subscription, paste the topic, allow notifications; on Android also switch on "instant delivery". Then [Send a test]. A test does not count towards the limit.
- **IMPLEMENT**, showing the topic is an exception to rule 5 in SHARED ("secrets never reach the web side"), since the phone must know it. It needs a POST, is answered with `Cache-Control: no-store`, and is hidden again when the page is left.
- **IMPLEMENT**, new or lost phone: a second phone subscribes to the same topic. [New topic] cancels what waits in the old one, then queues everything again. Old messages stay on the lost phone.
- **IMPLEMENT**: switching a kind off cancels its waiting messages with the next run. `send_messages` off cancels all.
- **VALIDATE**: two owners never share a topic; the topic is in no GET answer; a kind switched off and on; keyboard and axe as in 03b, Task 7.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S5-10 morning brief, under 40 words | 5 | Brief at its limit |
| S5-11 weekly plan | 5 | Weekly rows |
| S5-12 block starting, with link | 5; 05b, 3 | Block row, buttons |
| S5-13 not handed in | 5 | Due table |
| S5-14 something changed | 6 | Change tables |
| S5-15 connection | 5 | Connection table, PC off for 24 h |
| S5-16 (S) opportunity | 7 | Quiz and office hours |
| S5-20 3 a day, 5 if urgent | 2 | Worked example, generated weeks |
| S5-21 quiet hours, warned before | 2, 5 | Due table |
| S5-22 combine small updates | 2, 6 | 20 dates, lines |
| S5-23 never done, changed or passed | 3, 5, 6 | Cancelled when handed in, "still true" |
| S5-24 each type on or off | 8 | Switch test |
| S5-25 no grades or absence counts | 5 | "Nothing private" |
| S5-26 (S) offer to turn off | 7 | Ignored test |
| S5-40 48 hours ahead | 3, 4 | 5 days asleep, 47 hours by hand |
| S5-41 cancel or replace | 3 | Block moves |
| S5-42 once, even after a restart | 1, 3 | Database rule, simulation |
| S5-43 history and why | 1, 8 | History screen |
| Edge: weekend asleep | 3, 5 | Queue ends, one "last checked" message |
| Edge: paper hand-ins | 5 | Can't-tell row |
| Edge: finished early | 3 | Cancelled |
| Edge: two phones, new phone | 8 | New topic |
| Edge: 20 dates, one message | 6 | One sync |
| PRD part 4: a changed date "acts, and notifies" | 6 | Change tables |
| S5-01 to S5-04, S5-30 to S5-32, "Done when" | 05b | [Trace table there](#part-05b-the-app-on-the-phone) |

Section 5 has no L items.

### Validation Commands
As in [part 01a](01-canvas-connection.plan.md#part-01a-foundation): `npm run check`, `npm test`, `npm run build`, `npm run test:e2e`, `npm run audit`. No test uses the internet: the sender's address is the fake's.

`architecture.rs` also fails if `decide_messages.rs` or `outbox_step.rs` contains the name of a registered kind, or if SQL outside `crates/engine/src/notify` names its four tables (migrations and backup excepted).

### Acceptance Criteria
- [ ] Every trace row passes
- [ ] By hand: a test arrives; one waiting for 47 hours arrives; a replaced one arrives once, with the new text; with the PC asleep overnight the brief arrives
- [ ] On the user's phone, what a cancelled message looks like in the ntfy app is written down

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Messages arrive late or never | Medium | High | 0D-1, instant delivery, deadlines are also in the brief, and the sender can be replaced |
| 250 a day are used up by others on the network | Low | High | Shown at once. An ntfy account would give own limits, a later choice for the user. |
| 3 a day are too few for all blocks | High | Low | Rank, the brief names them, and the number is a setting |
| Someone learns the topic | Low | Medium | Random, no private facts, [New topic]. They could also send false messages, but those can't change anything in the app. |

### Notes
- **For Sections 7, 9, 10, 11**: call `register_message_kind` in your own area. Late slides (S7-13), "you marked a class missed" (S7), "a grade arrived" (S9-23), reviews due (S10): one `item` for each thing, a rank between 10 and 70, no edits here. **None of them is urgent**, because the PRD's list is closed. S7-03 adds a line with `goes_to: "weekly"`.
- **Confidence**: 8 out of 10. The rules and the outbox were tried against a fake. How ntfy behaves on the user's own phone is known only after 0D.

## Part 05b: The app on the phone
### Summary
The app opens from the phone's home screen on any network, keeps the last Today for when the PC is off, and says plainly when something was not saved. A block is started, finished or moved in two taps from its message, on a simple study screen with links, a timer and "How did it go?". It ends with the checks that close Section 5.

### User Story
As a student, I want to start, finish or postpone a block right from the message, so that following the plan takes less effort than ignoring it.

### Problem -> Solution
The plan lives on the PC, and the student does not -> the same screens on the phone, answered by the app on the PC, honest about what it can't do while the PC is off.

### Metadata
- **Complexity**: Medium (about 15 small files)
- **Source PRD**: [docs/prd/05-phone-and-briefs.md](../prd/05-phone-and-briefs.md): S5-01 to S5-04, S5-30 to S5-32, and "Done when"
- **Needs first**: [05a](#part-05a-messages)
- **Part 9 proofs**: none

### What Section 0 decides
Test 0D has no results yet.

| Result of 0D | What changes here |
|---|---|
| 0D-3: the page does not open on campus wifi, but does on mobile data | Task 1 adds "use mobile data for the app on campus" |
| 0D-3 fails on both | This part is not built. Messages (05a) stay, and the owner decides again. |
| 0D-4: only one button works, or none | Nothing. No button here acts by itself. |
| 0D-5: nobody is signed in after a restart | The phone sees the old copy until someone signs in to Windows |
| The phone type | Which steps of Task 1 Settings shows first |

### UX Design
```
STUDY (from the message, or Today)            PC IS OFF OR ASLEEP
 Bio catch-up                                 ! Can't reach your PC.
 Cell membranes. 3:00 - 4:00 pm                 Today as of 10:12 am:
 Exam in 4 days, worth 20%                     11:00  Stats lecture
 [ Start ]                                     Chem problem set 4, due 11:59 pm   [Canvas]
 [Slides]  [Assignment in Canvas]              12:15  History reading 3           [Material]
 [Later...]                                    [Done] was not saved. Your PC is off. [Try again]

 after Start                                  LATER...
   24 min   until 4:00 pm                      [In 30 minutes, 3:30 pm]
 [Slides]  [Assignment in Canvas]              [Tonight, 8:00 pm]
 How did it go?                                [Tomorrow, 3:00 pm]   overlaps nothing
 [Done] [Need more time] [Didn't do it]        [Let the app find a time]
```
| Touchpoint | Behavior |
|---|---|
| Message "Block starting" | Tap or [Study]: the study screen. [Material]: Canvas directly, also with the PC off. [Later]: the study screen with "Later" open. |
| Reaching Study | Study joins the screens that are one tap away on the phone, and quick add moves to the second group (03b, Navigation). "Study": the block that runs now, else the next one today, else "No block today" |

**Taps, from the message**: start = message, [Start]. Finish = message, [Done]. Snooze = [Later], a time. Two each (S5-30). Unlocking the phone is not counted.

### Mandatory Reading
[Part 05a](#part-05a-messages), all of it. [Part 01a](01-canvas-connection.plan.md#part-01a-foundation): Tasks 7, 8, 11. [Part 03b](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add): TODAY_VIEW, Task 3. [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan): BLOCK_ACTIONS, Tasks 3, 4. [Part 04a](04-planner.plan.md#part-04a-making-the-plan): STUDY_BLOCK.

### External Documentation
Checked 2026-12-26.

| Topic | Source | Key takeaway |
|---|---|---|
| Private HTTPS | [Tailscale Serve](https://tailscale.com/docs/features/tailscale-serve) | A real certificate for `<pc>.<tailnet>.ts.net`, only for devices in the user's network. The name appears in a public list. HTTPS is what allows installing and the offline copy. |
| Keeping it on, iPhone | [VPN On Demand](https://tailscale.com/docs/features/client/ios-vpn-on-demand) | While Tailscale is enabled it reconnects by itself. Another VPN app switches that off. |
| Keeping it on, Android | [Tailscale and Android management](https://tailscale.com/docs/integrations/mdm/google-workspace) | Android's "Always-on VPN" starts and restarts it. Only one VPN at a time on both systems. Battery use: **unverified**. |
| Installing | [MDN, installable web apps](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Guides/Making_PWAs_installable) | HTTPS and a manifest with name, 192 and 512 pixel icons, `start_url`, `display` |
| iPhone home screen | [Apple](https://support.apple.com/guide/iphone/open-as-web-app-iphea86e5236/ios) | Safari: Share, Add to Home Screen, "Open as Web App", Add |
| iPhone storage | [WebKit](https://webkit.org/tracking-prevention/) | Home screen apps keep their own storage, **apart from Safari's**, and are exempt from deletion after 7 days without use. Safari's copy is not exempt. |
| Links on Android | [web.dev, WebAPKs](https://web.dev/articles/webapks) | Links inside the app's address open the installed app. An old article: **confirm on the phone**. |
| Offline | [MDN, service workers](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API/Using_Service_Workers) | HTTPS only. A new version waits until the old pages are closed, unless told otherwise. |
| File list of a build | [Vite, build.manifest](https://vite.dev/config/build-options) | A text value sets where the list is written |
| Buttons in ntfy | [ntfy, actions](https://docs.ntfy.sh/publish/#action-buttons), source of the iPhone app 1.7.0 | Android shows when a button's request failed. **The iPhone app only logs it and shows nothing.** |

No new library.

#### Why no button acts by itself
ntfy could send a request to the PC straight from a button. We don't use that:
- On an iPhone a failed request shows nothing, so "not saved" (S5-31) would be impossible.
- Such a request has no `Origin` and no JSON from our page. The guard of 01a would need a hole for it, and a secret would have to travel inside the message, through ntfy.
- It saves one tap, and two are allowed.

So every button is a link. Opening it changes nothing (01a: GET never changes anything), and the change is a normal request from our own page, with Tailscale's identity and the guard of 01a. **Someone who learns the topic can send a false message, but can't change anything.**

### Patterns to Mirror
From the earlier plans, planned and not yet real code: SERVICE_AND_ROUTE_PATTERN, ERROR_HANDLING, TEST_STRUCTURE (01a), TODAY_VIEW (03b), BLOCK_ACTIONS (04b), MESSAGE_KIND (05a). This plan adds two, also **planned, not yet real code**.

#### STUDY_VIEW
```rust
// crates/rules/src/study/study_view.rs - GET /api/study/:block_id, and /api/study/now for the Study button. All words are ready.
pub struct StudyView {
    pub now: Timestamp,                            // the PC's time. The timer uses it, not the phone's clock.
    pub block: Option<StudyBlock>,                 // { id, title, purpose, time_text, reason_text, starts_at, ends_at, started_at,
                                                   //   minutes, links, outcome, can_answer }
    pub gone: Option<Gone>,                        // Removed | Answered: an old message was tapped
    pub later: Vec<LaterTime>,                     // { starts_at, label, warning }
    pub suggested_minutes: Option<u32>,            // for "How long did it take?"
}
```

#### OFFLINE_COPY
```
request                        with the PC                          without it (error, or no answer in 4 seconds)
a page                         network, keeps the start page        the kept start page, which then shows the copy
/assets/* (name has a hash)    kept copy first                      kept copy
GET /api/today                 network, keeps answer and its time   the kept answer, marked with its time
GET /api/study/reviews         as /api/today, from Section 10a on. Read only without the PC.
any other GET /api/*           network only, never kept             error "offline"
anything that changes data     network only, NEVER kept or queued   error "offline" -> "not saved"
```

### Files to Change
| File | Action | Justification |
|---|---|---|
| `src/web/public/app.webmanifest`, `src/web/public/icons/` (192, 512, maskable 512, 180 for iPhone), `index.html` | CREATE, UPDATE | Install |
| `src/web/service-worker.ts`, `src/web/core/offline-rule.ts`, `vite.config.ts` | CREATE, UPDATE | OFFLINE_COPY, as a pure function and its thin user, on the web side because it runs on the phone without the PC. Registered only when the page was opened over HTTP, never in the PC window. Built to `/sw.js`, with the file list at `asset-list.json`. |
| `crates/engine/src/core/http.rs`, `crates/engine/src/core/phone_listener.rs` | UPDATE | `Cache-Control`: `no-cache` for `/`, `/sw.js` and the manifest, one year for `/assets/*`, `no-store` for `/api/*`. The listener serves the web files that are built into the program. |
| `crates/rules/src/study/`: `study_view.rs`, `later_times.rs`, `suggest_minutes.rs`; `crates/engine/src/study/`: `study_view.rs`, `routes.rs` | CREATE | The study screen. Section 10 builds on this area. |
| `src/web/study/`: `StudyPage.tsx`, `StudyTimer.tsx`, `LaterMenu.tsx`; `src/web/core/`: `AppShell.tsx`, `call-api.ts`; `src/web/calendar/TodayPage.tsx`; `src/web/settings/PhoneSetup.tsx` | CREATE, UPDATE | Screens |
| `crates/engine/src/notify/kinds/block_start.rs`, `crates/engine/src/notify/routes.rs` | UPDATE | Links; `POST /api/messages/:id/opened` |
| `tests/e2e/section-5.spec.ts` | CREATE | The week with a moving clock |

### NOT Building
- Saving changes on the phone and sending them later. The plan may have changed by then, so it says "not saved" (S5-31).
- Offline copies of anything but Today (10a adds today's review cards, to read only). No chat, grades, documents or slides on the phone.
- Pause, extend, goal, notes, study rhythms, quizzes (Section 10). Slides as links (Section 6).
- An app from a store, notifications from the web app itself, a badge with a number.
- A rented server, or a phone app made with Tauri ([SHARED, A6](SHARED.md#a6-the-phone)).

### Step-by-Step Tasks

#### 05b, Task 1: Open it from the phone (S5-01, S5-02)
- **ACTION**: Write the manifest, icons and `PhoneSetup.tsx`.
- **MIRROR**: 01a, Tasks 7 and 11. The listener and the guard exist already.
- **IMPLEMENT**: `name` and `short_name` "Project COM", `start_url` `/`, `scope` `/`, `display` `standalone`, colors and icons from the approved `DESIGN.md`.
- **IMPLEMENT**, steps in Settings, each with a check mark the app sets itself where it can: 1. Tailscale on both devices. 2. "Phone access" on in this app, HTTPS on in Tailscale, `tailscale serve` running. 3. Open the address on the phone, [Allow] on the PC. 4. Home screen: the steps for iPhone or Android. 5. Keep Tailscale on: iPhone, VPN On Demand; Android, Always-on VPN. 6. ntfy (05a, Task 8).
- **IMPLEMENT**: messages need the phone's address for their links: it is the one approved in step 3. Until then they have no link and say "Open the app".
- **GOTCHA**: on an iPhone a link in a message opens the browser, not the app on the home screen. Both show the same, but each keeps its own offline copy, so both must have been opened once. Settings says so.
- **GOTCHA**: never `tailscale funnel`: it makes the page public. The guard refuses such requests (01a).
- **VALIDATE**: a Playwright check that the manifest and icons are complete; phone width; the guard tests of 01a with the phone address. By hand: installed on the user's phone, opened on wifi and mobile data.

#### 05b, Task 2: When the PC can't be reached (S5-03, S5-04, S5-31)
- **ACTION**: Build `offline-rule.ts`, the service worker, and the messages in `call-api.ts` and `TodayPage.tsx`.
- **MIRROR**: OFFLINE_COPY, ERROR_HANDLING
- **IMPLEMENT**: when it installs, it keeps `/` and every file named in `asset-list.json`. A new version takes over at the next opening, never in the middle of a page, and removes the older copies then.
- **IMPLEMENT**: Today from the copy says "Can't reach your PC. Today as of 10:12 am." With a copy from an earlier day: "This is Monday's page", and no NEXT card, because "next" would be wrong. The page tries again every 60 seconds and when it is looked at again.
- **IMPLEMENT**: `/study/<id>` without the PC shows the block from the kept Today, if it is there: title, time and links work, and the buttons say they can't be saved. Links go to Canvas addresses, never through the PC.
- **IMPLEMENT**, "not saved": every failed change keeps what was chosen on the screen and says "Not saved. Your PC can't be reached. [Try again]". **No answer after 10 seconds** is different: "We don't know if this was saved." The page then asks the PC again as soon as it can and shows what is really stored. All changes can be repeated safely (Task 3).
- **GOTCHA**: 403 from the guard is not "PC off". The copy is deleted and the page says that this device has no access.
- **GOTCHA**: "Forget this phone" in Settings deletes the copy. It holds today's classes and deadlines, no grades.
- **GOTCHA**: a phone can throw the copy away. Then the browser's own error page is all there is. This is written in Settings.
- **VALIDATE**: a table test of `offline-rule.ts` in Playwright's runner, without a page; Playwright, with `test-app`'s listener stopped: reopen Today, a copy from yesterday, [Done] (not saved, and still not after it is back until tapped again), an answer that gets lost after saving; a new build while a page is open; 403; no other `/api` answer is ever in the phone's storage.

#### 05b, Task 3: Start, finish, later (S5-12, S5-30)
- **ACTION**: Build the study routes, `later_times.rs` and the links in messages.
- **MIRROR**: BLOCK_ACTIONS, SERVICE_AND_ROUTE_PATTERN
- **IMPLEMENT**, links of "Block starting": tap and [Study] `/study/<block_id>?m=<message_id>`; [Material] the block's first link, straight to Canvas; [Later] `/study/<block_id>?m=...&later=1`. "Not handed in": tap and [Open] the task's panel, where 03b's [Done] is, and [Canvas]. All others: the screen they speak about.
- **IMPLEMENT**: the page reports `POST /api/messages/:id/opened` once (05a, Task 7), and takes `m` out of the address.
- **IMPLEMENT**, `later_times(block, free, now)`, pure. Offered only if the time is free, in the future and before the deadline, so usually without a warning:

| Choice | Time |
|---|---|
| In 30 minutes | Now plus 30, rounded up to 5 |
| Tonight | The first free start from 8:00 pm that ends before quiet hours |
| Tomorrow | The same clock time, else the first free start after it |
| Let the app find a time | `skip_block`: always offered |

- The first three call `move_block` with the exact start shown, which pins it (04b). Its warnings are shown afterwards with [Undo].
- **IMPLEMENT**, repeated taps and old messages:

| What happens | Answer |
|---|---|
| [Start] twice | `start_block` changes nothing the second time |
| The same answer or the same new time twice | The route sees that it is so already, answers "saved", and writes no second activity entry |
| A different answer later | Allowed, as in 04b. The last one counts. |
| The block has moved since | The same id, so the page shows the new time first |
| The block was removed, or answered on the PC | "This block is no longer in the plan" or "You marked this done at 3:50 pm. [Change]", with links |
| A block that is over a week old | No buttons (04b) |
| An id of another owner, or a made-up one | `not_found`, the same for both |

- **GOTCHA**: nothing happens on opening, not even with `later=1`. Otherwise any website could move blocks with a link.
- **VALIDATE**: a test for each row of both tables; the two-tap paths in Playwright, counted; a GET of every new address leaves the database unchanged; a forged request without `Origin` is refused (01a).

#### 05b, Task 4: The study screen (S5-32)
- **ACTION**: Build `StudyPage.tsx`, `StudyTimer.tsx`, `suggest_minutes.rs`.
- **MIRROR**: STUDY_VIEW
- **IMPLEMENT**, the page from top to bottom, one component each: head (title, purpose, time, reason), timer or [Start], links, **an empty place where Section 10 puts its tools**, "How did it go?" (`AnswerBlock` of 04b, not a second one).
- **IMPLEMENT**, the timer has nothing of its own to save: it shows the PC's time minus `started_at`, so it survives a reload, a locked phone and a second device. It counts up in minutes and shows the planned end. At the end, one quiet line: "Time is up. Finish, or go on." No sound, no message, since the student is there.
- **IMPLEMENT**, `suggest_minutes`: from `started_at` to now, rounded up to 5. More than twice the block's length, or never started: the block's length, since the student probably forgot. It can always be changed, and 04b stores it as `actual_minutes`.
- **IMPLEMENT**: [Start] on Today (04a) now opens this screen instead of the first link. Starting early is fine. Starting another block does not end the first: 04b asks about that one as usual.
- **IMPLEMENT**: after an answer: "Saved. Next: Stats lecture, 5:00 pm", from `pick_next`, and [Undo].
- **GOTCHA**: the screen may go dark while studying. Nothing is lost, so the phone is not kept awake.
- **GOTCHA**: a screen reader must not hear the timer every minute. It is read when asked for.
- **VALIDATE**: `suggest_minutes`: 24 minutes (25), 125 of 60 (60), not started (60), 118 of 60 (120); a phone clock 10 minutes wrong; reload; started on the PC, finished on the phone; block without links; keyboard and axe as in 03b, Task 7.

#### 05b, Task 5: The week as one story
- **ACTION**: Write `section-5.spec.ts` with a moving clock, the fake Canvas and the fake ntfy of 05a.
- **IMPLEMENT**, a week with 4 courses: Sunday's weekly plan; Monday normal; Tuesday the worked example of 05a, with real plans behind it; Wednesday 11 pm to Thursday 9 am the PC is off, the brief arrives anyway, and nothing is told twice after waking; Thursday 20 dates move; Friday the app is stopped in the middle of a send; Friday evening to Sunday evening asleep.
- **IMPLEMENT**, checked against what the **fake phone** received: no item twice; at most 3 normal and 5 in all on each day; nothing in quiet hours; every text was true at the moment it arrived, given what it says about when it was checked; every deadline that was not handed in was warned about, or the history says why not.
- The story has one change that crosses its delivery (the fake then sends both), and one send whose answer is lost.
- **VALIDATE**: take away `LOCK`, then the lookup, then step 1 of `decide_messages`, and see the story fail each time.

#### 05b, Task 6: Closing checks, by the user
- **ACTION**: Write the steps into Settings, "Check my phone", and note results in `docs/results/05-results.md`, without real course names.
- **IMPLEMENT**, access: 1. Wifi off, mobile data on: the app opens. 2. Tailscale off on the phone: the address does not open. 3. A device that is not in the user's Tailscale network: does not open. If the PC was ever shared with another person in Tailscale: they see "no access".
- **IMPLEMENT**, one real week, one night with the PC off. Each evening compare the phone with the history, and note: twice, outdated, missing, useless. "Useless" does not fail the check, but decides which kinds and ranks to change.
- **VALIDATE**: all three access checks hold; no message was doubled, outdated or missing; no day was over its limit. A late message that ntfy had accepted in time is noted as ntfy's, and three of them in a week mean trying another sender (05a, "What Section 0 decides").

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S5-01 any network, not public | 1, 6; 01a, 7 | Guard tests, access checks by hand |
| S5-02 home screen | 1 | Manifest check, by hand |
| S5-03 PC off: say so, last Today with its age | 2 | Listener stopped |
| S5-04 links straight to Canvas | 2, 3 | Offline links |
| S5-12 direct link to the material | 3 | Button links |
| S5-30 start, finish, snooze in two taps | 3 | Counted in Playwright |
| S5-31 "not saved" | 2 | [Done] with the PC off, lost answer |
| S5-32 study screen | 4 | Links, timer, answer |
| Edge: PC sleeps for a weekend | 5 | Story, Friday to Sunday |
| Edge: finished early, reminder queued | 5; 05a, 3 | Story |
| Edge: two phones, new phone | 1; 05a, 8 | Two approved visits, new topic |
| PRD part 7: Study one tap away on the phone | 4 | One tap in Playwright, at phone width |
| Done: one week without duplicate, outdated or missing | 5, 6 | Story, then by the user |
| Done: daily limit never broken | 5, 6; 05a, 2 | Story, generated weeks |
| Done: opens on mobile data, not on other devices | 6 | By the user |
| All others | 05a | [Trace table there](#part-05a-messages) |

### Validation Commands
As in [part 01a](01-canvas-connection.plan.md#part-01a-foundation): `npm run check`, `npm test`, `npm run build`, `npm run test:e2e`, `npm run audit`. `localhost` counts as secure in Edge, so the service worker is tested without Tailscale.

### Acceptance Criteria
- [ ] Every trace row passes, and the two-owner tests cover the new routes
- [ ] The three "Done when" lines in the PRD are ticked, all with the user's notes
- [ ] The Section 5 row in `docs/PRD.md` part 6 is updated

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Campus wifi blocks Tailscale | Medium | High | 0D-3, mobile data |
| Tailscale is off on the phone just when a message is tapped | High | Medium | Kept copy, Canvas links work without it, "keep it on" steps |
| An old version stays on the phone | Medium | Medium | `/sw.js` and `/` are never kept by the browser, takeover at the next opening |
| The iPhone app shows nothing offline, as only Safari was ever used | Medium | Low | Settings says to open both once |

### Notes
- **For Section 6**: add slides to the `links` of `StudyBlockView`, first in the list. The study screen and [Material] then show them. Use the Canvas address, so it works with the PC off.
- **For Section 7**: "unless the user is already looking at the screen". Set the candidate's `send_at` a few minutes after the change, and drop it once the page has shown the result: the page reports that, as it does for `opened`.
- **For Section 8**: Chat joins Today, Calendar and Study as the screens that are one tap away.
- **For Section 10**: pause and extend need columns of their own on `study_block`; the timer then subtracts the pauses. The area `crates/engine/src/study` exists.
- **Confidence**: 8 out of 10. The offline copy and the two-tap paths are plain web technology. Tailscale on campus and links on the user's phone are known only after 0D.
