# Shared rulebook for all implementation plans

Every plan in this folder follows this file. If a plan needs something different, change this file first and say why in the decision log. Product rules live in the [main PRD](../PRD.md); they win over everything here.

## Fixed decisions

| Topic | Decision | Why |
|---|---|---|
| Starting point | The old repo code was stale and is gone (tag `old-app-before-purge`). No plan may read it, copy it or build on it. | User's instruction |
| Language | TypeScript everywhere, strict mode | One language for server, web and shared types |
| Runtime | Node 26, for the app (Section 1 on). Section 0's scripts run on the installed 22.17. | Node 22 ends 2027-04-30. Node 26 is supported until 2029-04-30, and runs TypeScript directly. |
| Shape | One package, one server process that serves both the API and the built web app | Smallest thing that also moves to a cloud server |
| Web | React with Vite | Simple, no server framework needed |
| Look | [DESIGN.md](../../DESIGN.md) and `src/web/core/styles.css`, shown in `docs/design/today.html` and `states.html`. Every screen uses and extends them. | One look for all sections, chosen and checked once |
| Data | One SQLite database file plus one files folder, both under a single data folder set by configuration | Backup and moving are a copy |
| AI | Ollama on the PC, behind one internal boundary | PRD part 9 |
| Notifications / phone access | ntfy / Tailscale Serve, each behind one boundary, pending test 0D | PRD part 9 |
| Tests | Vitest, plus Playwright for a few whole-app checks | |
| Libraries | Picked in [part 01a](01-canvas-connection.plan.md#part-01a-foundation), "Chosen libraries": Fastify, Zod, React Router, built-in SQLite, Biome. Later plans reuse them, and add one only with a reason in the decision log. | Avoid drift |

## Folder layout

```
src/shared/        types and pure rules used by both sides
src/server/<area>/ core, backup, sources, canvas, documents, ai, knowledge, calendar, planner, notify, materials, attendance, chat, grades, study, service (Section 11 only)
src/web/<area>/    screens: core, settings, canvas, course, activity, then the same area names
tests/             mirrors src, plus support/ (test app, fake Canvas), fixtures/ (made up) and e2e/
ops/windows/       the only Windows-only code
ops/server/        Section 11 only: the rented server
experiments/       Section 0 only, throwaway
docs/design/       the look, as two pages to open in a browser
```

## Rules for every plan

1. Code decides, AI reads. Scheduling, dates, counts and grades are pure functions with no AI, no clock and no database inside; the current time is passed in.
2. Every table has an owner column, and every query filters by owner.
3. Times are stored in UTC, and shown in the school's time zone.
4. No Windows-only code outside one clearly named place.
5. Secrets never reach the browser, logs, AI or notifications. One exception: the ntfy topic, shown in Settings after a tap (05a, Task 8).
6. Each code file stays under 500 lines.
7. No unneeded abstraction. The five boundaries in PRD part 9 are the only planned ones.
8. Each task names its test. A section is finished only when its PRD "Done when" list is. It can be merged earlier, with the user's own checks still open: see the [build rules](../../.claude/build-rules.md).
9. Sketches in the plans show what is on a screen and in which order. DESIGN.md decides how it looks. New parts are added to `styles.css` and `states.html`, not to a style of their own.

## Plan format

- Path: `docs/plans/NN-short-name.plan.md`, using the `/ecc:prp-plan` template.
- One plan file for each section, named like its file in `docs/prd/`. A large section has parts inside that file (01a, 01b), built in order, each checked and committed alone. A part stays under 500 lines, but the file may be longer.
- There is no code to copy patterns from yet. "Patterns to Mirror" shows the exact pattern set by an earlier **plan**, with its file and heading, and is marked "planned, not yet real code". Never present invented code as existing.
- Include a trace table: every M and S requirement ID, and every "Done when" line and PRD part 9 proof for that section, mapped to a task and a test. L items are listed under NOT Building.
- The template's "stop and ask" becomes: pick the safest reversible default, and list it under "Needs the user" at the top of the plan.
- Tasks are in build order, small enough to check one at a time, each ending with a commit-sized result.
- Check outside facts against official docs and link them. Mark anything not checked as "unverified".

## Contracts

Names that more than one section uses. The plan that creates a contract adds it here in one row, and later plans use it exactly.

| Contract | Kind | Created by | Where defined |
|---|---|---|---|
| `CANVAS_PRIVATE_DIR` | Setting: folder for real course data used in development, outside the repo. Default `%USERPROFILE%\canvas-private`. | Section 0 | [Section 0 plan](00-prove-the-risks.plan.md), "Where things live" |
| AI scoring set, `scoring-set/<document-id>/` with the source file, `source.txt` and `answer.json` (`format_version` 1) | File format, permanent. Later sections may add optional lists, not rename fields. | Section 0 | [Section 0 plan](00-prove-the-risks.plan.md), Task 6 |
| AI pass rule: missed, wrong date, flagged uncertain, invented, real quote | Scoring terms | Section 0 | [Section 0 plan](00-prove-the-risks.plan.md), Task 8 |
| `docs/results/00-results.md` | Written results, with courses as Course A, Course B | Section 0 | [Section 0 plan](00-prove-the-risks.plan.md), Task 13 |
| Core data model: table names, key columns, and which section adds each | Database. Later sections may add, not rename. | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), "Core data model" |
| `STUDY_HOME` (default `~/.study-assistant`), `STUDY_PORT` (8787), `STUDY_KEY_FILE` | Settings from the environment | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), "Where things live" |
| `OwnerDb`, `resolveOwner(request)` | The only way to the database, and to the owner | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), REPOSITORY_PATTERN, Task 3 |
| `AppError`, `ErrorCode`, and the `{ error: { code, message } }` answer | Error shape. Areas add codes. | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), ERROR_HANDLING |
| `Secret`, `saveSecret`, `readSecret` | Secrets and log scrubbing | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), LOGGING_PATTERN, Task 4 |
| `recordActivity`, `registerUndo`, `undoActivity` | Activity log and undo | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), ACTIVITY_PATTERN |
| `Job` | Everything that runs on a schedule or after waking | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), JOB_PATTERN |
| `readSetting`, `saveSetting` | Student's settings, one list with defaults | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), Task 5 |
| `useApi`, `StatusLine`, `src/shared/time.ts` | Web shell, and showing times in the school's zone | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), Task 7 |
| `makeTestApp`, `architecture.test.ts` | Test app with two owners, and rule checks | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), TEST_STRUCTURE, Task 1 |
| `importRecords`, `RecordInput`, `recordKinds` | The one way outside data enters, from any source | Section 1b | [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection), IMPORT_PATTERN, RECORD_SHAPE |
| `CanvasSource`, `ReadResult` | Canvas boundary. The login stays inside `src/server/canvas`. | Section 1b | [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection), CANVAS_BOUNDARY |
| `ensureFile` | Get a course file's content, downloading only if needed | Section 1b | [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection), Task 9 |
| `connectionState`, `dueReminder` | Connection status and expiry reminders. Section 5 sends them. | Section 1b | [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection), Task 8 |
| Fake Canvas, `describeForEachLogin` | Test support | Section 1b | [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection), Task 3 |
| `openPublicUrl` | The only way to open an address outside Canvas. Refuses private network addresses. | Section 1b | [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection), Task 2 |
| `fillForm`, `FormJob`, `FormResult`, `AiModel`, `aiFor(db)` | AI boundary: read this text, fill in this form. "waiting" is a normal result. The queue always comes from `aiFor(db)`, also for `writeText`. | Section 2a | [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents), AI_BOUNDARY |
| UNTRUSTED_TEXT_PATTERN | How outside text is put in a prompt | Section 2a | [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents), UNTRUSTED_TEXT_PATTERN |
| `ParsedDocument`, tables `document`, `document_page` | Text of any file or page, by page | Section 2a | [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents), PARSED_DOCUMENT, Tasks 1, 2 |
| `locateQuote`, `normalizeForMatch` | The exact quote check | Section 2a | [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents), Task 3 |
| `resolveWhen`, `WhenContext`, `WhenResult` | Words to a date. Server only. | Section 2a | [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents), Task 4 |
| `npm run score -- <model>` | Scores any model on the scoring set | Section 2a | [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents), Task 8 |
| `fact` rows and who may write them, `chooseValue` | Sources, corrections and conflicts | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), FACT_MODEL, Task 2 |
| `DueValue` | A day, and a moment if a time was given | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), DUE_VALUE |
| `listTasks`, `TaskView`, `TaskType`, `Chosen` | How every section reads deadlines | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), TASK_VIEW |
| `course_entry` and its kinds | Meetings, topics, weights, policies, people, breaks, outside sites | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), Task 1 |
| `setUserValue`, `clearUserValue`, `addTask`, `hideTask`, `showTask` | Changes by the student, with undo | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), Task 5 |
| `matchItem`, `titleParts` | Same item or not | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), Task 3 |
| `QuestionInput`, `askQuestion`, `registerAnswer`, `answerQuestion`, `hideQuestion`, `listQuestions`, `QuestionCard` | Everything that waits for the student | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), QUESTION_CONTRACT |
| `addCanvasItems`, `updateCanvasDates` settings: `acts` or `asks` | How much the app does alone | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), Task 4 |
| `parse-calendar.ts` | Reads a calendar file | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), Task 6 |
| `reading`, `reading_item` | What the AI proposed, before it counts | Section 2c | [Part 02c](02-course-knowledge.plan.md#part-02c-syllabus-review-hidden-deadlines-and-coverage), READING_STATE |
| `checkCoverage`, `CoverageLine` | What was found and what is missing | Section 2c | [Part 02c](02-course-knowledge.plan.md#part-02c-syllabus-review-hidden-deadlines-and-coverage), COVERAGE_LINE |
| `listCourseEntries`, `EntryView`, `SourceLine` | Reading meetings, topics, weights and policies with their sources | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), TASK_VIEW |
| `Question`, `Answer`, `AnswerHandler`, `relevantOn` (order), `expiresOn` (when it goes) | Shapes of the question contract | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), QUESTION_CONTRACT |
| `schoolTimeZone`, `toDueValue` | The school's zone, and a day and clock time to a `DueValue`. Server only. | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), Task 1, DUE_VALUE |
| `ClassMeeting`, `listMeetings`, `changeMeeting`, `clearMeetingChange`, `addMeeting` | Dated classes with permanent ids. `regenerateMeetings` never touches `meeting_change`. | Section 3a | [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), CLASS_MEETING |
| `registerChangeHandler`, `announceChange`, `Change` | Tells later parts that something a plan depends on changed. Areas here: `course`, `meetings`, `busy`, `school_days`, `settings`. Later sections add theirs to the type. | Section 3a | [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), CHANGE_SIGNAL |
| Questions `term_dates`, `school_break`, `pattern_start`, `class_change`, `moved_class_left`, `exam_cluster` | What the calendar asks | Section 3a | [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), Tasks 3, 9 |
| `CalendarItem`, `listCalendar` | What calendar views draw. Section 4 adds `study_block` items. | Section 3a | [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), CALENDAR_ITEM |
| `TakenTime`, `listTaken`, `freeSlots`, setting `quietHours` | The planner's view of time. Study blocks are never in `listTaken`. | Section 3a | [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), TAKEN_TIME |
| `school_day`, `weeklyDays`, `planMeetings`, `examSlot` | School-wide days, repeating days, classes from a pattern, exams in the day | Section 3a | [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), Tasks 1, 4 |
| `addCourseEntry`, `hideCourseEntry` | Class times typed in by the student | Section 3a | [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), Task 3 |
| `pickNext`, `NextThing`, `BlockView` | What is next, and the shape Section 4's blocks must have | Section 3b | [Part 03b](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add), NEXT_THING |
| `describeDue`, `handInLabel` | Words for deadlines, for screens and messages | Section 3b | [Part 03b](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add), Task 1 |
| `compareQuestions`, `hiddenUntil` | Order of questions, and "Not now" | Section 3b | [Part 03b](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add), Task 4 |
| `readQuickAdd`, `QuickAddDraft`, `Choice` | One typed line to an item, without AI | Section 3b | [Part 03b](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add), QUICK_ADD_DRAFT |
| `makePlan`, `PlanInput`, `WorkItem`, `PlanOutput` | The planner: one pure function, minutes in and minutes out | Section 4a | [Part 04a](04-planner.plan.md#part-04a-making-the-plan), MAKE_PLAN |
| `collectWork` (`collect-work.ts`) | The one place that decides what gets planned. Sections 7, 9 and 10 add to it. | Section 4a | [Part 04a](04-planner.plan.md#part-04a-making-the-plan), Task 3 |
| `study_block`, `listBlocks`, `StudyBlockView`, `readShort` | Blocks and what is not in the plan. A moved block keeps its id. | Section 4a | [Part 04a](04-planner.plan.md#part-04a-making-the-plan), STUDY_BLOCK |
| `estimateFor`, fields `estimate_minutes` and `work_done`, `TaskView.estimateMinutes`, `isWorkDone`, `wordCount` | How long work takes, and that it is finished. `work_done` is not "handed in". | Section 4a | [Part 04a](04-planner.plan.md#part-04a-making-the-plan), Tasks 1, 2 |
| Settings `studyLimits`, `preferredStudyTime`, `studyBlocks`, `finishEarlyHours`, `changePlan` | What the plan must respect, and whether it may change by itself | Section 4 | [Part 04a](04-planner.plan.md#part-04a-making-the-plan), Task 1; [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan), Task 1 |
| `requestPlan`, `replanIfNeeded`, `PlanChange`, `Change` area `plan` | When the plan is made again. `plan` is announced after blocks changed. | Section 4b | [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan), REPLAN_PATTERN |
| `answerBlock`, `skipBlock`, `moveBlock`, `setPinned` | The only ways to act on a block, all with undo | Section 4b | [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan), BLOCK_ACTIONS |
| `clearDays`, `setLightDay`, `addExtraTime`, `clearDayLimit`, table `day_limit` | Sick, away, light and extra days | Section 4b | [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan), BLOCK_ACTIONS, Task 5 |
| `time_sample`, `learnedEstimate` | Real times, and what is learned from them | Section 4b | [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan), Task 7 |
| Questions `does_not_fit`, `pinned_problem`, `unfinished_work`, `old_work`, `plan_change`, `project_steps` | What the planner asks | Section 4b | [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan), Tasks 1, 3, 4, 6, 8 |
| `TaskView.joinedTaskIds` | Ids of tasks that were joined into this one. Anything that stores a `task_id` looks here too. | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), TASK_VIEW, Task 3 |
| `registerMessageKind`, `MessageKind`, `Candidate`, `MessageText` | The one way to tell the student something on the phone. `item` is told once, ever. | Section 5a | [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages), MESSAGE_KIND |
| `decideMessages`, `UrgentCase` | Limits, quiet hours, combining. Names no kind. The four urgent cases are closed. | Section 5a | [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages), DECIDE_MESSAGES |
| `Sender` | How messages travel. `ntfy-sender.ts` is the first. | Section 5a | [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages), SENDER |
| `notification`, `notification_item`, `seen_task`, `task_change` | Outbox and history; what changed on a task, from any source | Section 5a | [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages), Tasks 1, 3, 6 |
| Settings `sendMessages`, `messagesPerDay`, `weeklyPlanAt`, `messageKinds`, `hideNames` | What reaches the phone | Section 5a | [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages), Tasks 1, 8 |
| `StudyView`, `/study/<blockId>`, area `src/server/study` | The simple study screen. Section 10 adds its tools there. | Section 5b | [Part 05b](05-phone-and-briefs.plan.md#part-05b-the-app-on-the-phone), STUDY_VIEW, Task 4 |
| OFFLINE_COPY | What the phone keeps: the app's files, the last Today, and from 10a on today's review cards. Nothing else. Changes are never queued on the phone. | Section 5b | [Part 05b](05-phone-and-briefs.plan.md#part-05b-the-app-on-the-phone), OFFLINE_COPY |
| `startBlock`, `StudyBlockView.startedAt` | Starting a block, once | Section 4a | [Part 04a](04-planner.plan.md#part-04a-making-the-plan), STUDY_BLOCK |
| `MaterialView`, `listMaterials`, `readMaterialText`, tables `material`, `material_text` | Every course file, page, link and own file, and its text by slide. Ids are permanent. | Section 6a | [Part 06a](06-materials-and-lectures.plan.md#part-06a-the-library), MATERIAL, LIBRARY_CONTRACT |
| `searchMaterials`, `SearchHit` | Search with the slide number. `some_words` and `meaning` are only "the closest thing". | Section 6a | [Part 06a](06-materials-and-lectures.plan.md#part-06a-the-library), LIBRARY_CONTRACT, Tasks 4, 8 |
| Settings `materialSpaceMb`, `searchByMeaning` | Space for course files (4,000); the second AI model | Section 6a | [Part 06a](06-materials-and-lectures.plan.md#part-06a-the-library), Tasks 3, 8 |
| `matchLectures`, `readName`, `numberLectures`, `placeTopics` | Pure rules: which file belongs to which lecture, and why | Section 6b | [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), MATCH_LECTURES, Tasks 1 to 3 |
| `getLecture`, `listLectures`, `lecturesOf`, `LectureView` | Everything about one lecture. A `likely` file is always shown as "maybe". | Section 6b | [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), LECTURE_VIEW |
| `material_match` (app), `material_decision` (student) | Matching again never writes the second table | Section 6b | [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), Task 4 |
| `lecture_change` | "One lecture behind", and the professor's own count | Section 6b | [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), Task 1 |
| `Change` area `materials` | Files or status of a lecture changed, late slides included | Section 6b | [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), Task 4 |
| Questions `likely_match`, `lecture_count`, `no_slides`, `slides_move` | What matching asks | Section 6b | [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), Task 5 |
| `linksForBlock` | Slides first in `StudyBlockView.links`; `https` addresses before those that need the PC | Section 6b | [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), Task 7 |
| `markClasses`, `listMarks`, `Mark`, table `attendance`, `Change` area `attendance` | What the student said about a class. No row means attended. "Cancelled" is `changeMeeting`. | Section 7a | [Part 07a](07-attendance-and-catchup.plan.md#part-07a-attendance), ATTENDANCE |
| `AbsenceRule`, `countAbsences`, `absencesOf` | The course's rule, and the only place that counts. Always "your own count", never in a message or in `/api/today`. | Section 7a | [Part 07a](07-attendance-and-catchup.plan.md#part-07a-attendance), ABSENCE_RULE |
| `whatIf`, `Fact` | Facts about missing a coming class, unknown rule first. Section 8 shows them as they are. | Section 7a | [Part 07a](07-attendance-and-catchup.plan.md#part-07a-attendance), Task 6 |
| Questions `missed_week`, `absence_rule`, `absence_limit`, `old_catch_up`, `plan_catch_up`, `missed_exam` | What attendance and catching up ask | Section 7 | [Part 07a](07-attendance-and-catchup.plan.md#part-07a-attendance), Tasks 2, 4, 5; [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), Tasks 1, 5, 6 |
| `path` on a question's option | Opens a page of the app instead of answering | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), QUESTION_CONTRACT |
| `catch_up`, `listCatchUps`, `getCatchUp`, work key `catchup:<subjectId>` | Lectures and videos to catch up on, dropped ones included | Section 7b | [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), CATCH_UP |
| `planWithWishes`, `wishDeadline`, `series`, `place` | "By then, if it costs nobody anything", and an order. Called through `planWithExtra` once 09b is built. | Section 7b | [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), WISHED_PLAN |
| `work-store.ts`: `readWork`, `setWorkMinutes`, `finishWork` | Changing or finishing work, whether it is a task or not | Section 7b | [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), Task 1 |
| `plan_run.changes` | What a run did, so that undoing its cause can put it back | Section 4 | [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan), Task 2 |
| Settings `catchUpMinutes` (60), `addCatchUps` (`acts` or `asks`) | Catch-up blocks | Section 7b | [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), Task 1 |
| Message kinds `missed_week` (line only), `catch_up`, `late_slides` | Section 7's messages, none urgent | Section 7 | [Part 07a](07-attendance-and-catchup.plan.md#part-07a-attendance), Task 5; [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), Tasks 4, 5 |
| `isPrivate` on a question | Its words never go into the phone's kept copy of Today | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), QUESTION_CONTRACT |
| `registerChatAction`, `registerChatQuestion`, `Part`, `Found`, `Focus` | The one way to add something to Chat. The core names no action. The same name again replaces it. | Section 8a | [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does), CHAT_FORM, CHAT_REGISTRY |
| `ChatAnswer`, `AnswerLine` | A `fact` line must carry its source. AI text has its own kind of line. | Section 8a | [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does), CHAT_ANSWER |
| `chat_message`, `chat_proposal`, `rehearse` | History, and changes that wait for a tap | Section 8a | [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does), PROPOSAL, Task 6 |
| `collectActivities` | The activity ids written during a piece of work, to undo them together | Section 8a | [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does), Task 6 |
| `suggestMoves`, `raiseLimit` | A place for a block on a wished day, or the two nearest offers; a higher limit for any day | Section 8a, in the planner's folder | [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does), Task 5 |
| `tests/fixtures/chat/requests.ts`, `npm run chat-set -- <model>` | The fixed set of requests. Each new chat action adds rows. | Section 8 | [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does), Task 8; [Part 08b](08-chat.plan.md#part-08b-chat-that-explains-fast-and-safe), Task 6 |
| `writeText`, `WriteJob`, `AiModel.write` | AI text for the student to read, word by word. Never parsed, never acted on. | Section 8b | [Part 08b](08-chat.plan.md#part-08b-chat-that-explains-fast-and-safe), WRITTEN_TEXT |
| `holdBackground`, `warmUp` | Background reading waits while the student chats | Section 8b | [Part 08b](08-chat.plan.md#part-08b-chat-that-explains-fast-and-safe), Task 2 |
| Setting `chatSkipsConfirm` (off) | Small changes without a tap, only if the patterns read the whole sentence | Section 8a | [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does), Task 6 |
| `calculateGrade`, `finalWith`, `whatIsNeeded`, `GradeInput`, `Fraction` | The one grade calculation, in exact fractions, for server and browser. No floating point. | Section 9a | [Part 09a](09-grades.plan.md#part-09a-knowing-where-you-stand), GRADE_INPUT, CALCULATE_GRADE |
| `listScores`, `hasScore`; facts `score`, `score_use`, `grade_group` | The only way to a score. Never in `TaskView`, messages, `/api/today` or an AI prompt. | Section 9a | [Part 09a](09-grades.plan.md#part-09a-knowing-where-you-stand), COURSE_GRADING, Task 1 |
| `gradeOf`, `setCourseGrading`, table `course_grading`, `Change` area `grades` | Result, what is needed, Canvas's number and the reason; the student's choices for a course | Section 9a | [Part 09a](09-grades.plan.md#part-09a-knowing-where-you-stand), COURSE_GRADING |
| Record kind `course_total`; optional `groupExternalId`, `leftOutOfFinal`, `gradingType`, `gradedAt`, `neverDropExternalIds` | What Canvas says about grades. All field names are to be confirmed in 0A. | Section 9a | [Part 09a](09-grades.plan.md#part-09a-knowing-where-you-stand), Task 1 |
| `planWithExtra`, `PlanInput.extras`, `isAtRisk` | **The way to call the planner from now on.** Extra blocks only use time the finished plan left free. | Section 9b | [Part 09b](09-grades.plan.md#part-09b-grades-that-help), EXTRA_TIME, Task 1 |
| `collectExtras`, `pointsAtStake`, work key `extra:<taskId>`, block reason `target`, setting `gradePush` | Who gets extra time, and what an item can give or cost | Section 9b | [Part 09b](09-grades.plan.md#part-09b-grades-that-help), Tasks 1, 2, 4 |
| `readLateRule`, `late_until`; questions `missing_work`, `score_changed` | Until when late work counts; planning it after its due date | Section 9 | [Part 09b](09-grades.plan.md#part-09b-grades-that-help), Task 3; [Part 09a](09-grades.plan.md#part-09a-knowing-where-you-stand), Task 1 |
| Message kind `new_grade`; settings `gradePoints` | "A grade arrived in Bio", never which or what; the GPA scale | Section 9b | [Part 09b](09-grades.plan.md#part-09b-grades-that-help), Tasks 4, 5 |
| `pauseBlock`, `resumeBlock`, `extendBlock`, `studiedSeconds` | Pausing and extending a started block. The timer and the suggested minutes leave pauses out. | Section 10a | [Part 10a](10-study-mode.plan.md#part-10a-focus-sessions-notes-cards-and-reviews), Task 1 |
| `study_item`, `study_review`, `listItems`, `addCard`, `answerItem` | Cards, terms and questions. `next_on` null: not in the reviews. | Section 10a | [Part 10a](10-study-mode.plan.md#part-10a-focus-sessions-notes-cards-and-reviews), STUDY_ITEM |
| `afterAnswer`, `pickReviews`, `REVIEW_GAPS_DAYS` | When an item comes back, and which 20 are asked today | Section 10a | [Part 10a](10-study-mode.plan.md#part-10a-focus-sessions-notes-cards-and-reviews), REVIEW_SCHEDULE, Task 5 |
| Settings `reviewMinutes` (10), `studyRhythm` (off) | `buildInput` takes the review minutes off each day's `limit`. Reviews are no work item. | Section 10a | [Part 10a](10-study-mode.plan.md#part-10a-focus-sessions-notes-cards-and-reviews), Tasks 1, 6 |
| `study_note`, `LectureView.typedNotes` | Typed notes of a lecture. In no message, AI prompt or `/api/today`. | Section 10a | [Part 10a](10-study-mode.plan.md#part-10a-focus-sessions-notes-cards-and-reviews), Task 3 |
| `toPlainNotation` | Formulas as plain text (x², H₂O), and whether that worked. No HTML. | Section 10a | [Part 10a](10-study-mode.plan.md#part-10a-focus-sessions-notes-cards-and-reviews), Task 4 |
| `fillExamBlocks`, `refillExam`, `getExamPlan`, `topicsOfExam` | What goes into the exam blocks the planner made. Never when or how long. | Section 10b | [Part 10b](10-study-mode.plan.md#part-10b-exam-plans), EXAM_PLAN |
| `readCovers`, fields `exam_format`, `exam_allowed`; questions `exam_covers`, `exam_over` | What an exam covers and allows; "was the study time right?" | Section 10b | [Part 10b](10-study-mode.plan.md#part-10b-exam-plans), Tasks 1, 2, 5 |
| `mayHelp`, `course_study`, question `ai_rule` | The only place that says whether AI study help is allowed now: switch, live exam, open quiz. Asked when making and when showing. | Section 10c | [Part 10c](10-study-mode.plan.md#part-10c-study-help-from-the-ai), STUDY_HELP, Task 1 |
| `isGateOpen`, `madeWith`, `study_judgement` | Each kind of AI study help stays off until judged. Another model or instruction closes it. | Section 10c | [Part 10c](10-study-mode.plan.md#part-10c-study-help-from-the-ai), Task 5 |
| `checkQuestion`, `checkTerm`, `checkPoint` | What the AI wrote, against the slides. The only way into `study_item` and `study_made`. | Section 10c | [Part 10c](10-study-mode.plan.md#part-10c-study-help-from-the-ai), CHECKED_OUTPUT |
| Chat question `practice` | "Quiz me on..." gives a link. The list is at 44 names. | Section 10c | [Part 10c](10-study-mode.plan.md#part-10c-study-help-from-the-ai), Task 8 |
| `STUDY_MODE` (`pc`, `service`), `STUDY_PUBLIC_ADDRESS`, `makeTestApp({ mode })` | Configuration. All tests run in both modes. | Section 11a | [Part 11a](11-other-students.plan.md#part-11a-approval-official-login-and-the-move-to-a-server), Tasks 2, 5 |
| `openStudent`, `forEachStudent`, `service.db` | One folder for each student, and a small database without course data | Section 11a | [Part 11a](11-other-students.plan.md#part-11a-approval-official-login-and-the-move-to-a-server), STUDENT_FOLDER, SERVICE_TABLES |
| `officialLogin`, `SchoolLogin`, `permissions.ts` | The real login behind `CanvasLogin`. **A new Canvas endpoint needs a line there and a new yes by the school.** | Section 11a | [Part 11a](11-other-students.plan.md#part-11a-approval-official-login-and-the-move-to-a-server), OFFICIAL_LOGIN, Task 3 |
| `mayUseAi`, `AiStatus` `limit_reached` and `switched_off`, `gate_pass`, `school_rule` | Limit for each student, consent, school's rules | Section 11b | [Part 11b](11-other-students.plan.md#part-11b-running-it-privacy-and-the-pilot), AI_FOR_A_STUDENT, Task 1 |
| `docs/results/11-gates.md` | Gates, outside answers and costs, each with evidence | Section 11a | [Part 11a](11-other-students.plan.md#part-11a-approval-official-login-and-the-move-to-a-server), Task 1 |

## Decision log

| Section | Decision | Reason |
|---|---|---|
| 0 | The GitHub repo is public, so real course data stays outside it, and docs use course aliases only | Ignore rules alone can be bypassed by mistake |
| 0 | `experiments/` uses plain `.mjs` with no packages, an exception to "TypeScript everywhere" | Throwaway, nothing to install, deleted after Section 0 |
| 0 | The test token is encrypted for the Windows account, and only the user runs scripts that touch Canvas, never an AI agent | PRD part 11, and Canvas policy section 3(j) |
| 0, 1 | The app is built first, against a fake Canvas. Test 0A runs with the user's own token once 01b is ready for it, without waiting for the school. | The user's decision, 26 December 2026. A "no" from the school still stops the real connection. |
| 0 | 0B and 0C come after 0A, and course files come through the token instead of being saved by hand | The user's decision. By hand stays the fallback for blocked files. |
| 0 | First models to test: `qwen3.5:9b`, `qwen3.5:4b`, `gemma4:e4b`. No model is chosen until 0C has results. | Sizes suit the PC and its 33 GB of free disk |
| 0 | Every Ollama call sets `num_ctx`, and treats a cut-off answer as an error | The default is 4k tokens on this PC, which cuts long syllabi |
| 0 | Old code is removed only after the user's explicit OK, by a normal commit, with the tag `old-app-before-purge` | Keeps history and can be undone |
| 1 | Split into 01a (foundation) and 01b (Canvas), built in that order | Each can be checked alone, and both stay under 500 lines |
| 1 | Node 26 instead of Node 22 | Node 22 loses security fixes in April 2027. Needs the user to install it. |
| 1 | The token is encrypted with a key file outside the data folder, not with Windows account encryption | Windows encryption depends on being signed in, and the app starts before that. The same code works on a server. |
| 1 | Startup is a Windows task without a saved password (S4U), tried again every 5 minutes | Survives crashes. Whether it has internet before sign-in is tested in 0D-5. |
| 1 | A sync writes only `source_record`. User corrections and AI findings are `fact` rows. | No sync can overwrite a correction (PRD rule 5) |
| 1 | An item counts as removed only when its whole list was read | A failed page must not look like deleted work |
| 1 | The simulated official login lives in `tests/`, not in the app | PRD part 9: unused versions are not built |
| 1 | No Vite dev server. The web app is rebuilt on change and served by our server. | One address, one access guard |
| 1 | Canvas facts not in Section 0's table are marked "confirm in 0A", and Canvas's docs were not fetched again | Canvas policy section 3(j) |
| 2 | Split into 02a (reading), 02b (facts, calendar link), 02c (review, coverage), built in that order | Each can be checked alone, and 02b is useful without any AI |
| 2 | The AI copies the words ("Week 5"), and code works out the date. The AI's own guess is only a second opinion. | PRD rule 1 |
| 2 | Quotes must match exactly after fixed clean-up steps, and may not cut a word or number. No "almost the same". | "October 1" would otherwise be found inside "October 12" |
| 2 | Three small forms per syllabus, not one. The app's own score replaces 0C's as the final word. | Small models lose items in long forms |
| 2 | What the AI read waits in `reading_item`. It becomes a `fact` only when the student accepts it. | A misread date can't reach the plan |
| 2 | An accepted announcement or description becomes the student's own value, with the quote | The PRD ranks it as a suggestion only |
| 2 | If two sources agreed and Canvas then changed, the Canvas date is taken over. Every other disagreement asks. | Joins S2-22 with PRD part 4 |
| 2 | New libraries: `pdfjs-dist`, `mammoth`, `parse5`, `ical.js`; for photos only: `tesseract.js`, `@tesseract.js-data/eng`, `@napi-rs/canvas` | Each does something we should not write ourselves. Licences are in 02a and 02b. |
| 2 | Photos are read by OCR, not by the AI model | An AI could invent the sentence it quotes |
| 2 | An Ollama model that runs on another computer is refused | It can be called through the local address, and would send course text away |
| 3 | Split into 03a (time, classes, calendar) and 03b (Today, Needs you, quick add), built in that order | Each can be checked alone, and 03b stands on 03a's records |
| 3 | Class meetings are stored rows with permanent ids. The student's change to one class is in its own table, which updating never writes. | Sections 6 and 7 attach slides and absences to them, and no update can undo a change |
| 3 | When a pattern changes by itself, only classes from today on follow | Past classes carry attendance |
| 3 | A break named in one course is asked about for the others, not copied | It may be one professor's day off |
| 3 | Repeating busy times are a rule, worked out when read | Nothing hangs on a single one |
| 3 | We build the calendar views ourselves. FullCalendar 7 (MIT) is the fallback. | They only show things, a phone needs a list, and the server already does the time zones |
| 3 | All time zone work is on the server. The browser gets days, minutes and finished words. | Older phones lack `Temporal`, and a phone abroad must show the school's time |
| 3 | A personal calendar enters through `importRecords` as `personal_event`, and never becomes a task. All-day events don't block time. | One way in for outside data |
| 3 | Quick add uses fixed rules, not AI | Works at once, and the same line always gives the same item |
| 3 | New test library `@axe-core/playwright` (MPL-2.0) | Checks contrast and labels on every screen |
| 4 | Split into 04a (making the plan) and 04b (living with it), built in that order. Migrations `0007` and `0008`. | 04a is useful with one button, and 04b stands on it |
| 4 | No optimisation library and no property-test library | Earliest deadline first finds room when there is room, and every block can be explained. A seeded generator of our own is enough. |
| 4 | New work is never placed on today unless it would be late otherwise, or the student asks for extra time | Today should not change under the student |
| 4 | The 24-hour target gives way before anything goes short. The daily limit never does. | PRD part 8 and S4-32 |
| 4 | When it does not fit, time is shared out by weight, whole need first. The plan stays valid while the question is open. | "A 0.5% task never pushes out exam study", and ignoring a question must be safe |
| 4 | "Start earlier" is offered only for a day the student closed | The planner already starts earlier by itself when there is room |
| 4 | Undoing a change gives back the exact plan from before it. Undoing a plan pins what goes back. | Otherwise the next plan would move it again |
| 4 | Estimates and "finished" are the student's own facts, not planner tables | Undo, joining tasks and sync safety already work there |
| 4 | Learning is the middle of the last 5 real times, from 3 on, for each course and kind of work | Can be explained in one line, and one bad night does not matter |
| 4 | Project steps come from fixed lists, without AI. The AI only finds steps the professor wrote (02c). | A small model would give the same three words, slower |
| 5 | Split into 05a (messages) and 05b (the phone), built in that order. Migration `0009`. | 05a is useful with only the ntfy app, and 05b links from its messages |
| 5 | Every message is told once by a database rule on what it tells, not on its text | Restarts, new wording and moved times can't cause a second one |
| 5 | If it is unclear whether a message went out, ntfy is asked. If that is no longer possible, it is not sent again. | A missing message is better than a double one, and the app shows the thing anyway |
| 5 | Texts use clock times and "At 7:30 pm Canvas showed...", never "in 4 hours" or "you have not" | They may wait 48 hours while the PC is off |
| 5 | Buttons in messages are links into the app. No request is sent from a button. | An iPhone shows nothing when such a request fails, and the access guard would need a hole |
| 5 | A change that could not be saved on the phone is not kept for later | The plan may have changed by then. "Not saved" is honest. |
| 5 | The ntfy topic may be shown in Settings, after a tap. The only exception to rule 5. | The phone has to be told the topic |
| 5 | A "Canvas was last checked..." message always waits at ntfy, and each sync pushes it on | It is the only way to be told that the PC itself is off |
| 6 | Split into 06a (library, built whatever 0B says) and 06b (lectures). Migrations `0010` and `0011`. | 06a is useful alone, and only 06b depends on 0B |
| 6 | Search is SQLite's own FTS5, with its own copy of the text | Nothing to install. Pointing at another table's rowid breaks when a backup rewrites the file. |
| 6 | New libraries: `yauzl` and `saxes`, only in the reading worker | A PowerPoint file is a ZIP of XML from strangers. `jszip` unpacks without a limit. |
| 6 | Course files are never shown in an `iframe` or as HTML. The app shows its own text, and PDF pages drawn without scripts or links. | Files are untrusted |
| 6 | At most 4 GB of course files, and nothing fetched by itself below 10 GB free. The app deletes no original by itself. | 33 GB were free, and backups double each file |
| 6 | A lecture number counts only after the count was proven by a date or a tap | In a trial with made-up courses the looser rule confirmed wrong files, the strict one none |
| 6 | Matching uses no AI | Each reason can be shown, and the same files always give the same answer |
| 6 | After a cancelled class, topics move one class on, marked as not sure. Deadlines and exams never move. | S6-16, and rule 1 |
| 6 | Search by meaning compares all vectors in memory, no vector database. Off by default. | 8,000 slides took 6 ms |
| 7 | Split into 07a (marks, rules, count) and 07b (catch-up), built in that order. Migrations `0012` and `0013`. | 07a is useful alone |
| 7 | Absences are counted when shown, never stored | Undo, a cancelled class or a corrected rule can't leave a wrong number |
| 7 | The absence limit is read by fixed patterns from the quote, not taken from the AI's `limit`. Any doubt means "unknown". | "More than 3" allows 3, "3 or more" allows 2, and a small model mixes them up |
| 7 | A catch-up is ordinary work with a loose deadline (14 days or the next exam) and a wish to be done before the next class | A full week must not report a catch-up that fits next week. Tried on 10,000 weeks: no other work lost time. |
| 7 | Undoing a change puts back what that run moved, where it still stands untouched, and keeps later changes | One rule for all undo. Exact if nothing else happened. |
| 7 | The email draft is a fixed text without AI, and can only be copied | A model invents friendly reasons |
| 7 | Absence limits warn in the app only | No message may contain an absence count (S5-25) |
| 8 | Split into 08a (answers, actions, undo, history) and 08b (explaining, speed, planted text), built in that order. Migration `0014`. | 08a works without any AI |
| 8 | Fixed patterns read first, and only if every word fits. The AI reads the rest. | Instant, works with the AI off. In a trial they read 35 of 59 requests and none of 30 tricky sentences wrongly. |
| 8 | The AI copies words into a form of five fields. Code rejects words the student did not type. | It can't invent a course, day or number |
| 8 | All 41 names are shown to the model at once. Two steps only if the measured set fails. | A second call costs time |
| 8 | The call that chooses an action never sees text from outside, not even a title. The call that explains has no form. | S8-31 holds even with a model that obeys planted text |
| 8 | What is from the course files is labeled by code for a whole answer, not by the AI for each sentence | A small model can't be trusted to say where it knows something from |
| 8 | A card is made by running the change and rolling it back | It shows the real warnings, and never offers what would be refused |
| 8 | No Markdown, links or pictures from AI answers, no second chat model, no tool loop, no MCP | Smaller, and nothing to abuse |
| 9 | Split into 09a (knowing) and 09b (using), built in that order. Migrations `0015` and `0016`. | 09a is useful without the planner, messages or Chat |
| 9 | Grades are calculated in exact fractions (`BigInt`), and only rounded when shown. A cutoff is compared with the unrounded number. | 8.33 and 0.1 have no exact floating-point value, and a letter can hang on it |
| 9 | Group weights count in full as soon as the group has a score; "need" is worked out from the final total | Believed to be Canvas's way, so a difference has a reason. To be confirmed in 0A. |
| 9 | Dropped scores: the set that leaves the best result, not the lowest percentages | With different points the two differ (67.5% against 50% in the example). Checked against every combination on 5,000 courses. |
| 9 | A missing item counts as 0 unless the student switches it off | The safer number, as in the PRD's example, and always said beside it |
| 9 | What-if is worked out in the browser and has no route and no table | What is never sent can't be mixed up with real scores |
| 9 | A difference from Canvas is explained by trying each reason, at most two together. None fits: "I don't know why". | With more reasons, chance fits too |
| 9 | The push is a second pass into free time, 30 to 60 minutes, at most 3 courses, never today, days under three quarters of the limit | It can't cost other work anything. On 5,000 weeks no other block changed. |
| 9 | A grade message names the course only, not the item | S9-23, and the text passes through ntfy, Apple and Google |
| 10 | Split into 10a (sessions, notes, cards, reviews), 10b (exam plans) and 10c (everything with AI), built in that order. Migrations `0017` to `0019`. | 10a and 10b ship even if the local AI fails |
| 10 | Reviews use fixed gaps of 3, 7, 14, 30 and 60 days, in our own few lines. Not SM-2 or FSRS. | Two buttons are enough, anyone can check a date by hand, no permission or dependency needed. Every answer is stored, so it can be changed later. |
| 10 | Reviews lower the daily limit by 10 minutes and have no clock time | The planner's 13 rules stay as they are |
| 10 | The planner decides when exam study happens, and a pure function only fills the blocks with topics | One scheduler. A rating never moves a block. Tried on 20,000 made-up exams. |
| 10 | Unknown coverage: assume everything since the last exam, say "assumed", ask once | prd/10 |
| 10 | Summaries go through a form, not `writeText` | Each point needs a quote that code can check |
| 10 | The AI gives an answer and three wrong ones, and code makes the choices | The answer can't be missing from them |
| 10 | Each kind of AI help opens only after the student judged it on 5 decks: 45 of 50 for questions | In the trial a question with the sense turned around passed every check by code |
| 10 | A syllabus that mentions AI switches AI study help off until the student answers | The app can't judge what a professor's sentence allows |
| 10 | The app asks "Are you taking it now?" while an online quiz is open | It can't see whether a quiz was started |
| 10 | Formulas are plain text, and the slide shows the original. No math library. | Slide text has lost its raised digits anyway. KaTeX is the fallback. |
| 10 | The phone also keeps today's review cards, to read only | The rule "changes are never kept on the phone" stays |
| 11 | Split into 11a (gates, outside questions, audit, login, server, the user's move) and 11b (AI limit, running, privacy, review, pilot) | The user can live on the server and stop there, before anyone else's data is on it |
| 11 | One folder with its own database for each student. The owner column stays as a second lock. | A forgotten filter finds nothing of others, and export, deletion and restore are one folder. SQLite's own docs describe this use. |
| 11 | No change to another database engine | `OwnerDb` answers at once, database servers don't, so every caller would change. Whole student folders move to a second server first. |
| 11 | Sessions in a `__Host-` cookie with `SameSite=Lax`, and a leave code for students whose school ended the login | Message links must open signed in. Export and deletion must work without Canvas. |
| 11 | ntfy is replaced by web push on the server. `web-push` and `yazl` are added. | ntfy's limit is for one internet address, so for all students together. Encrypting and ZIP are no place for own code. |
| 11 | Outside answers (school, Instructure, law, costs) are questions with an owner and evidence | Nothing is guessed, and an open one blocks its task |
| All | The look was designed before Section 1, as real CSS with no framework: a transit timetable with one flat color for each course, and no gradients | The user wants it clean and modern, and not like a generated template |
| All | The app is called "Project COM" for now. It is written in one place in the code. | The name is not final |
| All | On the phone, the bottom bar ends up as Today, Calendar, Study, Chat, More. Until Sections 5 and 8 add theirs, it also has Needs you and Add. | PRD part 7 wants these four one tap away, and five is what fits at 320 px |
| All | Until the user installs Node 26, the project brings its own as the dev dependency `node@26` | Nothing is installed on the PC, and `npm run` uses it. Tried on 27 December 2026: 26.15.1, with `node:sqlite`. |
| All | One plan file for each section. The former files 01a, 01b and so on are now parts inside it, with the same labels. | The user asked for it. Labels such as "05a, Task 8" still work. |

## Discrepancy log

Filled in by each agent when it checks the plan before its own.

| Checked plan | Checked by | Problem found | Fix |
|---|---|---|---|
| PRD and prd/00 | Section 0 | The 0E message did not mention the API or AI, but PRD part 15 says AI use must be disclosed | Added one sentence to the message in prd/00 |
| PRD and prd/00 | Section 0 | prd/08 says the 3-second chat target is confirmed in 0C, but 0C did not measure it | Added to 0C's measures |
| PRD and prd/00 | Section 0 | PRD part 14 gives Section 0 two questions (phone type, PC availability) that prd/00 never asked | Added to "Before starting" in prd/00 |
| PRD and prd/00 | Section 0 | PRD part 15 left ntfy's 3-day delay limit to be confirmed | Confirmed in the ntfy docs, row updated |
| 00 plan | Section 1 | Test 0D-5 did not check for internet before sign-in, and the plan had softened Microsoft's "no access to the network" to "network shares". Section 1 needs to reach Canvas at that point. | Exact wording restored, and the test page now shows whether the internet works |
| 00 plan | Section 1 | The Canvas probe refused any other address, so its own file download test would fail if Canvas redirects downloads | Downloads may redirect, over https and without the token |
| 00 plan | Section 1 | If the token died halfway, every remaining course would have been marked "blocked" | On a 401 the probe checks the login again, and stops if it is dead |
| 00 plan | Section 1 | The private-words check misses names, without an error, if the list is saved as "UTF-8 with BOM" (tried it) | Task 2 says which encoding to pick |
| 00 plan | Section 1 | The startup script assumed the admin window was already in the repo folder. It opens elsewhere. | Added the line that goes there |
| 00 plan | Section 1 | S2-12 needs quiz time limits and attempts, but 0A never tried to read them | Added to the assignments row of 0A's table |
| PRD and prd/01 | Section 1 | PRD part 11 promises "delete everything", but only Section 11 had a requirement for it | Added S1-36 to prd/01 |
| SHARED | Section 1 | Node 22 was fixed as the runtime, but its support ends in April 2027 | Changed to Node 26, see the decision log |
| 01b plan | Section 2 | `ReadResult` "ok" meant "complete list", but Task 4's hidden-files list and Task 2's skipped items are never complete. Real files would have been marked removed. | Added `isComplete` to it |
| 01b plan | Section 2 | A "login still works" answer was reused for a minute. A token that died in that minute would make every later page look blocked for a day (S1-23). | Asked every time |
| 01b plan | Section 2 | "Refuse private network addresses" had no rule, and sat in the Canvas folder where the calendar link can't use it | Exact rule, in `src/server/core/public-fetch.ts` |
| 01a plan | Section 2 | `readSetting` took a schema and default at every call, while Task 5 and SHARED say there is one list | It now reads both from the list |
| 01a plan | Section 2 | The route example would not compile (Fastify types the input as unknown), and a body could replace the id in the address | Added `readInput`, address wins |
| 01a plan | Section 2 | No task created `makeTestApp`, which every test uses | Added to Task 3 |
| prd/02 | Section 2 | "Disagreement asks" and part 4's "a changed Canvas date acts" contradict each other when an old syllabus disagrees | One sentence added under "Which source wins" |
| 02b plan | Section 3 | A question about "Oct 12 or Oct 14" was dropped after its one date, `relevantOn`. On Oct 13 it would vanish while Oct 14 could still be true. | Added `expiresOn`, the last possible date |
| 02b plan | Section 3 | Every Canvas calendar event became a deadline. A weekly "Lecture" event would be 28 tasks, and "Midterm 2 review" would be joined with Midterm 2. | Events carry a start and end, and only `isDeadlineEvent` ones become tasks |
| 02b plan | Section 3 | Only the knowledge folder may read `fact`, but nothing let others read class times, breaks or topics | Added `listCourseEntries` |
| 02b plan | Section 3 | `SourceLine`, `Question`, `Answer` and `AnswerHandler` were used but never defined | Defined in the two contracts |
| 02b plan | Section 3 | "The school's time zone" had no source without Canvas, and no function turned a day and time into a `DueValue` | Added `schoolTimeZone` and `toDueValue` |
| 02b plan | Section 3 | The question card needed two taps (choose, then save), but S3-11 asks for one | One button per answer |
| 02b plan | Section 3 | "Tentative" shared a field with "worked out", so a tentative "Week 5" date lost its "worked out" mark (S2-04) | Tentative is only on the task |
| 02b, 02c plans | Section 3 | `document:<slot>` was never defined. A new syllabus posted as a new file would have left the old one's dates in place. | The slot is the document's role, stored on `document` |
| 02b, 02c plans | Section 3 | An exam's room had no field to go into | Added `place` |
| 02a, 02c plans | Section 3 | "No class on Thursday" was read without its day, and a room change for one day would have changed every class | Added `when_text`. One-day changes go to Section 3. |
| 02a, 02b plans | Section 3 | The form had no place for "every other week" or "first half only", though the data model did | Added `pattern_text`, checked in the review |
| 02a plan | Section 3 | A comment said quick add uses the AI | Removed |
| Section 1 plans | Section 3 | None found, apart from the new tables now named in 01a's data model | - |
| 03a plan | Section 4 | A pattern with other weekdays is a new entry. Its classes would have got new ids, so a cancelled class came back, and absences lost their class. | The new entry takes over the dropped row of the same course, kind and day |
| 03a plan | Section 4 | A pattern that starts in week 8 would have added classes back to week 1 | `from` applies whenever the course already had classes of that kind |
| 03a plan | Section 4 | "From today on" makes a second entry with the same natural key | The day is added to the key |
| 03a plan | Section 4 | An online exam open for a week, without a known time limit, would have become a 2-hour exam | No limit known: more than 4 hours counts as a window |
| 03a plan | Section 4 | Only two of the changes a plan depends on were said to be announced. Busy times, quiet hours, moved classes and unfollowing were not. | Table of who announces what, and the area `settings` |
| 03b plan | Section 4 | `running` and `finished` in `BlockView` were not defined | Defined |
| 02b plan | Section 4 | When two tasks are joined, one id vanished, and blocks or scores pointing at it with it | The row stays with `joined_into`, and `TaskView` has `joinedTaskIds` |
| 01a plan | Section 4 | The data model lacked the planner's tables | Added |
| prd/04 | Section 4 | S4-03 asks to finish 24 hours before, but exam study runs up to the evening before (its own table, and prd/10) | One sentence: the target is for work that is handed in |
| 04a plan | Section 5 | Planning an overfull week again with nothing changed moved blocks in about 5 of 20,000 weeks, and rule 7 hid it behind "when everything fits" | Step 8 keeps the old blocks unless a heavier item really gains. Tried on 20,000 weeks: none move. Rule 7 now always holds. |
| 04b plan | Section 5 | The "nothing changed" check compared with the blocks from before the plan, so after every plan that moved something the week was planned again | The hash is taken after saving, and after an undo |
| 04a plan | Section 5 | It was not said that `wish` is worked out again before each piece. Example 2 (60 + 30) needs that. | One half-sentence |
| 04a plan | Section 5 | The activity text in Task 7 did not match example 1 | 10 h 45 in 10 blocks |
| 04a plan | Section 5 | [Start] stored `started_at`, but no function did it and no view showed it | Added `startBlock` and `startedAt` |
| prd/05 | Section 5 | "Due in 4 hours" and "not handed in yet" can be false when a waiting message arrives | One sentence above the examples |
| 05a plan | Section 6 | An urgent change that waits as a question (exam moved today, deadline now within 48 hours) fell under "a question about something within 3 days", so it was not urgent | The first row that fits counts, open questions included |
| 05a plan | Section 6 | An exam's room was watched, but no text or row said what is told when it changes | One text without the room, and the row for exams within 7 days |
| 05a plan | Section 6 | After two tasks are joined, the same deadline could be told again under the other id | `joinedTaskIds` are looked at |
| 05b plan | Section 6 | None found. That [Material] needs an `https` address is handled in 06b, Task 7. | - |
| 01a plan | Section 6 | The "every table has `owner_id`" test would fail on the helper tables SQLite makes for a search table | Tables of type `shadow` are left out |
| prd/06 | Section 6 | "Lecture number that fits the count" plus the topic can both be wrong together after a cancelled class the app never heard of | One sentence: the count must have been checked once |
| 06a plan | Section 7 | Hits in unfollowed courses were taken out after `LIMIT`. In a trial 60 slides of an old course hid all 13 real hits. | Filtered inside the query. It reads 500 rows, so "8 more in this file" can be counted. |
| 06a plan | Section 7 | Task 4's test "a removed page is not found" contradicted Task 1, where the text of removed files stays | The test names both cases |
| 06b plan | Section 7 | The proof of the count asked for two files with a number **and** a date. Course A has one, so lectures 3 and 4 would not be confirmed as its table says. The trial had counted date-only files too. | "Whose class is known from a date in the name or from the student" |
| 06b plan | Section 7 | `LectureFile` had no status, so nobody could show a likely recording as "maybe" | Added `status` |
| 06b plan | Section 7 | "Then two topics share that class", but a lecture had room for one | `topics` is a list for matching; the view joins the titles |
| 06b plan | Section 7 | How the reading of a topic is found, and the question about slides of a cancelled class, were not defined. With 0B under 4, the student's own files had no status. | All three defined |
| 04a, 04b plans | Section 7 | Undo was exact only if nothing else had happened, and otherwise not described | One rule, and `plan_run.changes` |
| 04b plan | Section 7 | Estimates and "finished" were written as facts of a task, but a catch-up is not a task | `work-store.ts` in 07b |
| 02b plan | Section 7 | An option of a question could not lead to a page, and an absence policy had no place for lates or lab limits | Added `path` and `absenceRule` |
| 07a plan | Section 8 | The absence count could still reach the phone's kept copy: `/api/today` carries `firstQuestion`, and `absence_limit` has the count in its words | `isPrivate` on a question (02b). Today counts it but doesn't show its words (03b). |
| 07a plan | Section 8 | "What if" added a class that was already marked a second time, and had no words for courses with points or without a limit | Both defined in Task 6 |
| 07a plan | Section 8 | The weekly line says "Tap to say", but nothing said that the page it opens shows the question | One sentence in Task 5 |
| 07b plan | Section 8 | The item of the message held `marked_at`, so changing missed to excused would tell the same catch-up twice | `opened_at` |
| 07b plan | Section 8 | "The next class" was not said to be after now. For a class of last week it could be over, and the block would say "Before the next class" about the past. | The first class after now |
| 07b plan | Section 8 | `catch_up` had no `line`, so nobody could tell what happens on a day without room | Line added |
| 04b plan | Section 8 | Only today can get more time by a function, but the PRD's example raises tomorrow's limit | `raiseLimit`, built in 08a, Task 5 |
| 08b plan | Section 9 | The chat answer became a stream, so 04b's hook ("before the answer is sent") came too late for changes made inside a message: a typed "yes", a one-tap choice, "undo that" | `handle-message.ts` calls `replanIfNeeded` itself (08b, Task 1) |
| 08a, 08b plans | Section 9 | The model that chooses an action was given the student's last two messages. A tapped choice or suggestion is stored as one, and its label holds course names and titles from Canvas. That broke the barrier of S8-31. | Only typed messages are passed on. `read_by` has `suggestion`, and the marker test covers both. |
| 08a plan | Section 9 | A typed "yes" would have applied the ticks as the server made them, also a part the student had unticked on the card | The page sends the ticks along (`ticked`) |
| 08a plan | Section 9 | `skip_facts` had no line type for facts of `whatIf` without a source: a `fact` line needs one, and a `note` may hold no number | They are `own` lines |
| 08a plan | Section 9 | "I was sick Monday to Wednesday" about past days called `clearDays`, which is only for today or later (07a) | Only days from today on are cleared. For past days the card has only the classes. |
| 08a, 03a plans | Section 9 | `apply` returns warnings, but `changeMeeting` returned nothing. For busy times no function was named. | `changeMeeting` returns its warnings, and 03a names `addBusyTime` |
| 08a, 06b, 04b plans | Section 9 | Chat used the tables `lecture_change` and `plan_run`, which only their own folders may read | `changeLectures` (06b, Task 1) and `listPlanChanges` (in `replan.ts`, built in 08a) |
| 08b plan | Section 9 | In "plan my week", an answer to `does_not_fit` was no proposal, so "undo that" would have undone an older change | It is stored as an applied proposal (08b, Task 4) |
| 04a plan | Section 9 | Its note told Section 9 to raise the `weight` of items in a weak course. Weight decides who goes short, so that could push out exam study of another course. | Note replaced: a second pass (09b, Task 1) |
| 01a plan | Section 9 | The data model planned a `score` table with `is_what_if`, so real and tried scores would share a table | Row replaced. Real ones are facts, tried ones are not stored. |
| 09b plan | Section 10 | A pinned or started extra block would have vanished: `main` got no work item for it, and 04a removes blocks without one | `main` gets an item for each such block. Rule 14 says what it compares. |
| 09b plan | Section 10 | Extra blocks have no `task_id`, so nothing gave them links or words | Those of the task named in the key; `describe-block.ts` added to the files |
| 09a plan | Section 10 | The activity for a changed target could name it. 04b shows activities as "Because" on Today, which the phone keeps. | It says "Target changed", without letter or number |
| 09b plan | Section 10 | Chat row 19 asked "In which course?" though only one course has scores | It answers. With two or more it asks. |
| 09a, 09b plans | Section 10 | Worked grade examples calculated again by hand: no error | - |
| 04a, 08b plans | Section 10 | Notes told Section 10 to give reviews a shorter shortest block, and to use `writeText` for summaries, where no quote can be checked | Both notes replaced (10a, Task 6; 10c, Task 3) |
| 10a plan | Section 11 | "Known before its day: nothing changes" left the card due for its exam again at once. In a run, 10 known cards were asked 210 times in exam week. | Only `lastOn` becomes today. Now 30 times. |
| 10a plan | Section 11 | "Missed: back in 3 days" could be later than the day already set, so a missed card came back after a known one | Or on its set day, if sooner. Run over 160,000 answers: never later now. |
| 10a plan | Section 11 | Reviews lower the plan's daily limit, and 04b and 08a write `day_limit` from the plan's numbers. An accepted raise was 10 minutes too small. | The review minutes are added back before writing |
| 10a plan | Section 11 | With the PC off, the phone's kept review cards stayed open during an exam (S10-41) | The kept answer carries the exam times |
| 10b plan | Section 11 | Not said when a topic of several lectures counts as missed | If one of its lectures does |
| 10c plan | Section 11 | A quiz with several attempts can still be taken after the first hand-in, but help opened then | "Handed in" ends the question only for a quiz known to allow one attempt |
| 10c plan | Section 11 | During an exam or quiz, cards written by hand stayed in the reviews. 10a had left that to 10c. | Left out too |
| 10c plan | Section 11 | The switch for a course missed search by meaning and the export of AI cards (S10-40) | Both added |
| 10a, 10b, 10c plans | Section 11 | Worked examples calculated again by hand (dates, 225 minutes in 15 parts, three exams, gate numbers): no error. No second scheduler found. | - |
| 01a plan | Section 11 | **Closed road (PRD part 9, number of users):** files were named by content only, so two students shared one, and one student's clean-up would have deleted the other's (S11-22) | The owner's id is part of the path, in backups too |
| 01a plan | Section 11 | Not said that jobs run for each owner | One ticker, all jobs, each owner |
| 02a plan | Section 11 | **Closed road (AI model with many users):** `fillForm` didn't know whose call it was, so no limit for each student was possible | The queue comes from `aiFor(db)` |
| 02a plan | Final | `aiFor(db)` stood only in a comment. No task built it, and it was in no contract row, though 11b depends on it | Built in 02a, Task 6; added to the `fillForm` row |
| 05a plan | Final | "Tasks not done" could be read as `isWorkDone`. An essay that is finished but not handed in would then have got no alarm. | Only "handed in" silences `hand_in`, the brief and a change message |
| 07b plan | Final | Late slides were told only while the catch-up was open. It is usually done before the next class, so slides two days late were never told (S7-13). | Also told once when it is done, for 14 days, without a new block |
| 07b plan | Final | Only `markClasses` announced a change. Dropping or keeping a catch-up, [Plan it again] and a ticked video never asked for a plan. | Every change of `catch_up` announces `attendance` |
| 07b plan | Final | "3 catch-ups are planned" on the lock screen is an absence count | Text without the number |
| 07b, 09b plans | Final | `findChoices` and `pullForward` had to call the new planner function, but their files were not in the lists | Added to both |
| 09b plan | Final | After the update every score that was already there would have counted as new. "Gone if the page was opened" had nothing that stores it. | `has_score` starts as null, first look is silent; the condition is removed |
| 09b plan | Final | It asked for 200 ms where 07b allows 500 ms with wishes | Both named |
| 10a, 10c plans | Final | The review minutes are added back in four files, and the switch and live quizzes change `reviews.ts` and `meaning.ts`. None were listed. | Added to the files |
| 11a plan | Final | The invite was lost on the trip to Canvas and back, so no new student could have joined | `sign_in.invite_hash` |
| 11a plan | Final | The guard refused the login page's own scripts. After a school ended, "everything stays readable" was untrue once the session was over. | Both said exactly |
| 11b plan | Final | "Gone after 14 days" holds for the far backups, but copies of `service.db` made before updates were kept by number, not by age | Deleted after 7 days |
| 11b plan | Final | `web-push-sender.ts` lay in a folder that doesn't exist | `src/server/notify` |
| SHARED | Final | `Change` area `settings` was listed under 04b, but 03a defines and announces it. 05a uses 03a's `class_change`, which had no row. | Rows corrected and added |
