# PRD: Project COM (name for now)

Status: draft 2 for review, 2026-12-26. Requirements only, no code decisions beyond what keeps the product possible.

This is the main document. Each section has its own detailed file in [docs/prd](prd/), and each of those files gets its own implementation plan before any code is written.

## 1. The product

> When I miss a lecture or a deadline changes, my week replans itself, and my phone tells me what to study next, with the link.

It is a personal academic assistant that connects to Canvas, reads everything the professor posted, and runs the semester's logistics. It knows what is due, what was covered, what was missed and what it is worth. It turns that into a realistic plan, adjusts the plan when life happens, and puts the right material in front of the student at the right time. The student's only job is to study.

### The problem

A college student is their own project manager, with no training and five clients who don't talk to each other. Each professor uses Canvas differently. One puts deadlines on assignments, one puts them in a syllabus PDF, one announces them in class and posts a note two days later. Slides are in modules, or files, or a linked site, under names like `Ch5_final_v2`.

Every week the student has to:

1. Collect what is due from all of those places, and hope nothing was missed.
2. Guess how long each thing takes.
3. Fit it around classes, work and sleep.
4. Redo all of it when something changes.
5. Find the actual material before studying can start.

Missing one lecture sets off a second round of the same work. The result is that planning eats study time, or planning doesn't happen and deadlines do the planning instead.

### Why existing tools fall short

| Tool | What it does well | Where it stops |
|---|---|---|
| Canvas itself | Holds the official data | Shows only what the professor entered properly. No planning. |
| DormWay | Reads syllabi, imports the calendar link, answers questions, grade what-if | Imports a [calendar link](https://dormway.app/features/canvas-integration). Its site says the student still decides how to spend study time. No absence tracking, missed-lecture catch-up or automatic study blocks were found on the pages checked. |
| Google Calendar | Shows time | Knows nothing about courses |
| Manual planners | Flexible | The student does all the work |

### Evidence

- First-hand: the user tried DormWay, and it got many things wrong and missed others. Specific examples: **TBD, collect from the user**. They become test cases in Section 2.
- Assumption, tested in Section 0: professors post slides in Canvas consistently enough to match them to lectures.
- Assumption, tested in Section 0: a small AI model on the user's PC can read real syllabi reliably enough.

### Who it is for

- **Now:** one student, on their own Canvas account and their own PC.
- **Later, only if Section 11 is approved:** other students at a school that agrees.
- **Not for:** professors, parents, or anyone wanting coursework done for them.

## 2. A week with the app

This is the target experience. Every feature should make some part of it true.

**Sunday, 6 pm.** The phone says: "Your week is ready: 11 hours, heaviest day Wednesday." The user opens it, sees the plan, and moves one block. The app asks: "Did you miss any classes last week?" They tap Friday's biology lecture. A 60-minute catch-up block appears on Monday with that day's topic, slides and the recording link.

**Monday, 8 am.** The morning brief: "2 classes. Bio catch-up at 3. Chem problem set due tomorrow, not submitted yet."

**Monday, 3 pm.** They tap the notification. The study screen opens with the slides, the topic and a timer. At the end it asks three quick questions from the slides. They miss one, and that idea comes back on Thursday.

**Tuesday, noon.** The history professor posts: "Essay now due Friday instead of Monday." The app notices, shows the quote, and asks. One tap accepts it, and the week rearranges itself without touching the block they pinned.

**Wednesday, 9 pm.** They skipped tonight's block. No guilt message. It moves once, to Thursday.

**Thursday.** They type: "can I afford to skip stats tomorrow?" It answers: "You've missed 2 of 3 allowed. There is a quiz tomorrow worth 2%. If you go, you keep your last absence."

**Friday.** A grade arrives. The app says what they now need on the final for a B+, and gives chemistry slightly more time next week.

## 3. Rules the whole app follows

1. **Code decides, AI reads.** AI reads documents, writes practice questions and understands chat. Ordinary code handles dates, counts, grades, scheduling and notifications.
2. **Every fact has a source.** Each date shows where it came from, with a link or quote.
3. **Conflicts are shown, not hidden.** If two sources disagree, the app asks. Until it is answered, the plan uses the earlier date.
4. **Gaps are shown.** Each course lists what was not found.
5. **The user's corrections win.** No sync may overwrite one.
6. **Canvas is read-only.** The app never submits, posts or changes anything in Canvas.
7. **It does not do coursework.** It organizes, explains and quizzes. It never writes something to hand in.
8. **Failure is loud.** If a sync, login or AI step fails, the app says so and shows the age of its data.
9. **No guilt.** Missed work is replanned or dropped on purpose. There is no growing pile of red.
10. **Everything can be undone,** and an activity log shows what the app did and why.
11. **AI output is labeled** as AI-generated wherever it appears.

## 4. How much it does on its own

The user wants the load taken off, so the default is to act. The app holds back only where a mistake would cost something.

| Level | Meaning |
|---|---|
| **Acts** | Does it, records it, can be undone |
| **Asks** | Prepares it, and waits for one tap |
| **Never** | Only the user can do this |

| Action | Default |
|---|---|
| Add an assignment that Canvas lists with a date | Acts |
| Update a due date that changed on the Canvas assignment itself | Acts, and notifies |
| Create, move or resize study blocks | Acts |
| Create a catch-up block after a lecture is marked missed | Acts |
| Add items the AI read from a syllabus | Asks, once for the whole syllabus |
| Change a date because an announcement mentioned it | Asks |
| Use slides marked "likely" for a lecture | Asks |
| Drop or shorten work that does not fit | Asks |
| Change a course's absence limit or grade weights after review | Asks |
| Mark a lecture as missed | Never without the user saying so |
| Submit work, message a professor, post anything | Never |

Every "Acts" row can be switched to "Asks" in settings. All questions wait in one place, the **Needs you** list, so the app never interrupts to ask something that can wait.

## 5. Feature map

M = must have for the section to be done. S = should have, included unless it blocks the section. L = later, recorded so it is not lost. Details and IDs are in the section files.

| Area | Highlights |
|---|---|
| **Canvas connection** | Guided setup, choose courses, scheduled sync, change history, expiry reminders, backup and restore |
| **Course knowledge** | Syllabus reading, hidden deadlines inside assignment descriptions, two-part discussion deadlines, outside homework sites, conflict detection, coverage report, professor and office-hours card, late-day tracking |
| **Calendar and Today** | Today screen, Needs you list, week and month views, semester crunch map, busy times, quick add, personal calendar import |
| **Planner** | Automatic study blocks, time estimates that learn, project breakdown, daily limit, "won't fit" warnings, pinned blocks, a reason for every block |
| **Phone and briefs** | Morning brief, Sunday weekly plan, not-submitted alarms, change alerts, quiet hours, act from the notification |
| **Materials and lectures** | Searchable library of all course files, slides matched to lectures, recording links, late-posted slides detected, upload your own notes |
| **Attendance and catch-up** | One-tap missed, absence limits, catch-up blocks, "can I afford to skip?", professor email draft to copy |
| **Chat** | Ask about anything in the courses, make changes by typing, quick answers with sources |
| **Grades** | Current grade, what-if, "what do I need", drop-lowest rules, time shifted to where it matters |
| **Study mode** | Focus sessions, summaries, practice questions, flashcards with spaced review, exam plans |
| **Other students** | Official Canvas login, accounts, privacy controls |

## 6. Scope and order

| # | Section | Result for the user | Depends on | Status | Plan |
|---|---|---|---|---|---|
| 0 | [Prove the risky parts](prd/00-prove-the-risks.md) | We know the idea works on real courses | - | planned | [plan](plans/00-prove-the-risks.plan.md) |
| 1 | [Foundation and Canvas connection](prd/01-canvas-connection.md) | Canvas data arrives and stays fresh | 0 | planned | [plan](plans/01-canvas-connection.plan.md) |
| 2 | [Course knowledge](prd/02-course-knowledge.md) | Every deadline in one place, with gaps shown | 1 | planned | [plan](plans/02-course-knowledge.plan.md) |
| 3 | [Calendar and Today](prd/03-calendar-and-today.md) | One screen says what matters today | 2 | planned | [plan](plans/03-calendar-and-today.plan.md) |
| 4 | [Planner](prd/04-planner.md) | The week plans itself | 3 | planned | [plan](plans/04-planner.plan.md) |
| 5 | [Phone and briefs](prd/05-phone-and-briefs.md) | The phone says what to do next | 4 | planned | [plan](plans/05-phone-and-briefs.plan.md) |
| 6 | [Materials and lectures](prd/06-materials-and-lectures.md) | Each lecture links to its slides | 2, 3 | planned | [plan](plans/06-materials-and-lectures.plan.md) |
| 7 | [Attendance and catch-up](prd/07-attendance-and-catchup.md) | A missed lecture becomes a study block | 4, 5, 6 | planned | [plan](plans/07-attendance-and-catchup.plan.md) |
| 8 | [Chat assistant](prd/08-chat.md) | Ask and change things by typing | 7 | planned | [plan](plans/08-chat.plan.md) |
| 9 | [Grades](prd/09-grades.md) | Know where you stand and what it takes | 2, 4 | planned | [plan](plans/09-grades.plan.md) |
| 10 | [Study mode](prd/10-study-mode.md) | The studying itself gets easier | 4, 6 | planned | [plan](plans/10-study-mode.plan.md) |
| 11 | [Opening it to others](prd/11-other-students.md) | Classmates install the app and log in officially | MVP and school approval | planned | [plan](plans/11-other-students.plan.md) |

- **First usable version: Sections 0 to 5.** It finds everything, shows today, plans the week and notifies the phone.
- **MVP: Sections 0 to 8.** Adds lectures, catch-up and chat. This is the first version that is clearly more than DormWay.
- **Full product: Sections 0 to 10.** Adds grades and studying tools.
- **Section 11** is a separate decision.

A bigger feature list makes the order more important, not less. Nothing from a later section enters an earlier one, and each section must be useful on its own.

**Out of scope:** dining, campus events, weather, other school platforms, doing or submitting coursework, group features, social features, app-store apps, multi-year degree planning.

## 7. Screens

| Screen | Answers | First built in |
|---|---|---|
| **Today** | What matters right now? | 3 |
| **Needs you** | What is the app waiting on me for? | 3 |
| **Calendar** | What does my week or semester look like? | 3 |
| **Course** | Everything about one class: deadlines, lectures, materials, absences, grade, professor, coverage | 2 |
| **Library** | Where is that file or topic? | 6 |
| **Study** | Help me do this block | 5 (simple), 10 (full) |
| **Chat** | Just tell me, or just do it | 8 |
| **Activity** | What did the app do, and why? | 2 |
| **Settings** | Connection, limits, quiet hours, how much it does alone, AI, backup | 1 |

On the phone, Today, Calendar, Study and Chat are one tap away. All screens work with a keyboard and a screen reader, use readable contrast, and never rely on color alone. How they look is being redone: the first design was rejected on 27 December 2026. No screen is built before the owner has approved the new one.

## 8. Defaults

All of these are proposals, and the user can change each one.

| Setting | Default |
|---|---|
| Sync | Every hour while the PC is on, plus on demand |
| Daily study limit | 3 hours on weekdays, 4 on weekend days |
| Quiet hours | 10 pm to 8 am |
| Study block length | 25 to 90 minutes, with a 10-minute break between blocks |
| Finish target | 24 hours before the deadline |
| Notifications | 3 a day, and up to 5 when something is urgent |
| Weekly plan | Sunday, 6 pm |
| Morning brief | When quiet hours end, so 8 am. Students with earlier classes end quiet hours earlier. |

## 9. Keeping the roads open

A road counts as open only if we test it during development. Five parts of the app are likely to change, so each sits behind one boundary, and each has a check that runs from the section shown.

| Part | Start with | Can change to | Rule that keeps it open | Proof |
|---|---|---|---|---|
| **Canvas access** | The user's own token | Canvas's planned user API keys, or school-approved login | Only the connection part knows how login works. Everything else asks it for Canvas data. | Section 1: the same sync passes with a token and with a simulated official login whose access expires hourly |
| **Getting data without the API** | Calendar link and file upload | Another approved importer | Everything arrives as the same kinds of records, whatever the source | Section 2: with the token removed, the app still works from the link and uploads |
| **Where it runs** | One desktop app on the user's Windows PC | Another PC. Later another system, or a server, by putting a new shell around the same core. | The core knows no window and nothing about Windows. All data lives in one database and one files folder. | Section 1: restore a backup into a clean copy and run it, and run the core in a test program without a window |
| **AI model** | Small model on the PC | Bigger local model, or a cloud model with consent | Every AI job is "read this text, fill in this form", and code checks the result | Section 2: any model can be scored on the same set of real syllabi |
| **Number of users** | One | Many, each with the app on their own PC | Every record has an owner from the first day | Section 1: two test users cannot see each other's data |

### Every login route, decided

| Route | Status | Reason |
|---|---|---|
| Own token | **Build first** | Works for this user today. Expires every 30 days. |
| Calendar link and uploads | **Build as backup** | Needs no API access, but brings in less. |
| Canvas user API keys | **Keep ready** | Instructure's announced replacement for tokens. Needs admin approval, uses official login. |
| "Log in with Canvas" for many users | **Keep ready, Section 11** | Each school's admin must issue a key. |
| Browser extension | **Parked** | Canvas policy bars connecting with technology it has not approved. It could feed the same importer, but only with permission. |
| Collecting Canvas passwords | **Closed for good** | Unsafe, and likely to break on two-step login. |

We do **not** build unused versions of these. We build the boundary and the proof, and add a route when it is needed.

## 10. How it fits together

```
Canvas API ----+
Calendar link -+--> Records with sources --> Cross-check --> Course facts
Uploads -------+          ^                                      |
                          |                 +--------------------+---------+
                    AI reads files          v                    v         v
                          |              Planner          Attendance    Grades
                          v                 ^  |                 |         |
                       Library              |  |                 |         |
                          |                 +--|-----------------+---------+
                          v                    v
                     Study mode     Screens (PC and phone) + notifications + chat
```

On the PC it is one desktop app with its own window and a tray icon. It holds the screens, the rules, the database and the background work, and keeps working when its window is closed. The local AI model runs beside it on the same PC. The phone opens the same screens over a private connection to that app, so it needs the PC to be awake and signed in for anything new.

| Core record | What it holds |
|---|---|
| Course | Term, meeting times, professor, absence policy, late policy, grade weights |
| Fact | A value, its source, a quote or link, when it was seen, and any user correction |
| Task | Something with a deadline: assignment, quiz, exam, reading, discussion post, project step |
| Class meeting | One dated lecture, lab or section: attended, missed, excused or cancelled |
| Material | Slides, notes, a page or a recording, with a link and any matched class meeting |
| Study block | A time, a purpose, links, whether it is pinned, and how it went |
| Score | A grade, what it counts toward, and whether it is real or what-if |
| Study item | A practice question or flashcard, its source page, and when to review it |
| Notification | What to send, when, and whether it was sent |
| Activity | What the app or user changed, why, and how to undo it |

## 11. Privacy and safety

- Course data, files, grades and chat stay on the user's PC by default.
- What leaves it: requests to Canvas, short notification messages, the private connection to the user's own phone, and backups if the user picks a cloud folder. Notifications never include grades or absence counts.
- A cloud AI is used only if the user turns it on, and the app says exactly what would be sent.
- The token is stored encrypted by Windows for the user's account, and is never shown again after setup, logged, backed up, or given to the AI.
- Text inside course files is treated as information only. A file cannot make the app do anything.
- The user can export or delete everything.
- Course files are for the user's own study and are never shared or republished.

## 12. How we know it works

We believe an assistant that finds everything, plans the week and handles missed lectures will take planning off the student's hands. We'll know we're right when these hold for four straight weeks of a real semester.

| Measure | Proposed target | How it is checked |
|---|---|---|
| Graded work found | Every item is either found or listed as a gap | Compare with a hand-made list for each course |
| Wrong dates shown as certain | 0 | Every correction the user makes is logged |
| Deadlines missed because of the app | 0 | User report |
| Lectures matched to material | At least 7 in 10, with none wrong while marked "confirmed" | User confirms or rejects matches |
| Time spent planning | Under 10 minutes a week | User estimate, weekly |
| Study blocks completed | At least 60% | Block history |
| Notifications | Within the daily limits in part 8 | Notification history |
| Still in use | Opened at least 5 days a week | App history |

## 13. Risks

| Risk | Likelihood | Impact | Response |
|---|---|---|---|
| Canvas policy does not clearly allow a personal tool | Medium | High | Ask the school in Section 0. The calendar link and uploads stay working as a fallback. |
| Tokens are retired (December 2027 at the earliest) | High over time | High | Official login is simulated in Section 1 and swapped in later |
| Token expires unnoticed | High | Medium | Early reminders, and old data stays usable |
| Slides are missing or badly named | High | High | Section 0 decides the design, and the app never guesses silently |
| AI misreads a date | High | High | Quotes checked by code, one review, cross-checking |
| AI writes a wrong practice question | High | Medium | Every question links to its slide, and one tap removes it |
| PC is off, asleep, or nobody has signed in since it started | Medium | Medium | Notifications queued ahead, the phone keeps the last Today, and one waiting message says when Canvas was last checked |
| User starts ignoring the app | Medium | High | Daily limit, few notifications, no overdue pile |
| Project grows too big to finish | High | High | Strict section order, and the app is useful from Section 5 on |

## 14. Open questions

- [ ] What exactly did DormWay get wrong? (Section 2 tests)
- [ ] iPhone or Android? (Section 0)
- [ ] Is the PC on most of the day, and is it with the user during the semester? (Section 0)
- [ ] When does the semester start, and which courses are first?
- [ ] How many study hours a day is realistic, and what are the real quiet hours?
- [ ] Which calendar does the user already use, if any? (Section 3)
- [ ] Do any professors restrict AI study tools? (Section 10)
- [ ] What should the app be called? "Project COM" for now.

## 15. Facts this relies on

Checked 2026-12-25. Recheck the Canvas rows before starting Sections 1 and 11.

| Fact | Source |
|---|---|
| Tokens for non-admin users last at most 30 days | [Canvas deploy notes, July 2026](https://community.instructure.com/en/en/kb/articles/664627-canvas-deploy-notes-2026-07-15) |
| No retirement date for tokens is set; December 2027 is the earliest. Planned replacements use admin approval and official login. | [Instructure blog, Nov 2026](https://community.instructure.com/en/instructure/discussion/667667/security-first-api-access-our-plans-to-move-beyond-user-generated-access-tokens) |
| Apps with several users must use official login, and may not ask others to paste tokens. Official login access lasts one hour and can be renewed. | [Canvas OAuth docs](https://developerdocs.instructure.com/services/canvas/oauth2/file.oauth) |
| API use needs Instructure's authorization. MCP servers and unapproved technologies are prohibited, and AI use must be disclosed. | [Canvas API policy](https://www.instructure.com/policies/canvas-api-policy) |
| The calendar link carries events and assignments, not to-do items | [Canvas student guide](https://community.canvaslms.com/t5/Student-Guide/How-do-I-view-the-Calendar-iCal-feed-to-subscribe-to-an-external/ta-p/331), seen in search results only |
| ntfy can delay a message up to 3 days. Anyone who knows a public topic name can read it, so use a long random one. | [ntfy docs](https://docs.ntfy.sh/publish/). Delay limit confirmed in the docs 2026-12-26; real delivery is tested in 0D. |
| ntfy on iPhone can't take back a delivered message, and shows nothing when a button's request fails. ntfy.sh allows 250 messages a day for each internet address. | [ntfy docs](https://docs.ntfy.sh/publish/), [issue 1945](https://github.com/binwiederhier/ntfy/issues/1945), and the iPhone app's source, 2026-12-26. So buttons open the app instead. |
| Tailscale Serve can share an address on the PC with only the user's own devices, and supports Windows | [Tailscale docs](https://tailscale.com/docs/features/tailscale-serve) |
| Ollama lists the user's RX 7600 graphics card as supported on Windows, and can force AI output into a fixed form | [GPU](https://docs.ollama.com/gpu), [structured outputs](https://docs.ollama.com/capabilities/structured-outputs) |

## 16. How to use these documents

1. Take the next pending section and write an implementation plan for it alone, from its file in `docs/prd`.
2. The plan must cover every M item, every "Done when" line, and any proof from part 9 assigned to that section. S items are included unless they block the section. L items are not built.
3. Build it, check it on real courses, then update the status table in part 6.
4. If reality disagrees with a document, change the document first.
