# Implementation plan: Section 11, Opening it to others

The one plan for this section. It has 2 parts, built in this order. Finish one part, run its checks and commit before starting the next.

| Part | What works after it |
|---|---|
| [11a Approval, official login and the move to a server](#part-11a-approval-official-login-and-the-move-to-a-server) | Only if a school agrees: official login, and your own data on a server |
| [11b Running it, privacy and the pilot](#part-11b-running-it-privacy-and-the-pilot) | Only after 11a: 5 to 10 invited students, then a decision |

Inside a part, "this plan" means that part, and "Task 3" means that part's Task 3. A task in another part is written with its label, such as "11a, Task 3".

## Needs the user

### For part 11a
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | The gates, and the stop after stage 2 | Nothing is built |
| 2 | Free or paid, and who covers hosting and AI (PRD) | Free for the pilot, paid by you, with a monthly amount you fix in stage 2 |
| 3 | One school or several (PRD) | Built for several, started with one |
| 4 | A server costs money every month, and holds your data on a rented computer | Not rented before stage 3 |
| 5 | Keep the PC version? | Yes. The same code runs both ways, and your data can move back. |

### For part 11b
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | Where the AI runs and who pays (Task 1) | No AI for other students. Everything that needs none works. |
| 2 | The most you will pay for AI in a month | 0. Nothing is sent before you write a number. |
| 3 | Who does the outside review (Task 8). Not you, not an AI, not a friend who helped build it. | No review, no pilot |
| 4 | Will you look twice a day during the pilot, and in finals week? (PRD) | "No" means: the pilot ends before finals week |
| 5 | Which address do students write to, and who stands in when you are ill? | The help form only. Without a second person the stop rule of Task 9 is stricter. |
| 6 | Whom to invite. Friends find it hard to say no. | People who asked, not people you asked twice |

Q2 to Q8 and Q11 to Q13 of part 11a must be answered by now. A task that needs one names it.

## Part 11a: Approval, official login and the move to a server
### Gate: nothing here is built until all of this is true
| # | Must be true (PRD) | Evidence, in writing | Who |
|---|---|---|---|
| G1 | The MVP met its targets for four straight weeks of a real semester | The table of PRD part 12, filled in for each week, in `docs/results/11-gates.md` | User |
| G2 | A school agrees to official login, with its conditions (0E) | The reply, kept in `CANVAS_PRIVATE_DIR` because it holds names. In the repo only "School A, yes, date". | User asks, school answers |
| G3 | The user still wants to run a service for other people | Three sentences by the user: who is on call in finals week, for how long, and what happens if they stop | User |

One "no" or one missing paper: stop. The app on the PC goes on as before, and nothing is lost.

**The stages, and where to stop** (PRD, "Order"):

| Stage | Result | Stop here if |
|---|---|---|
| 1 Approval | G1 to G3, and the school's conditions as a list | The school's conditions can't be met |
| 2 Costs and duties | Every question below has an answer with its evidence | **They are not acceptable to the user.** No money is spent and no account opened before this point. |
| 3 Server, user alone | This plan, Tasks 2 to 8. Two weeks of real use. | It is worse than the PC version, or takes more care than the user wants to give |
| 4 Review | [11b](#part-11b-running-it-privacy-and-the-pilot), Tasks 1 to 8 | A serious finding can't be fixed |
| 5 Pilot | 11b, Task 9: 5 to 10 students, four weeks | Any stop rule there |
| 6 Decision | Go on, stay small, or close | - |

**This plan will be old when it starts.** Canvas's rules, login and products are changing (PRD part 15). Task 1 checks every line marked "recheck at start" before any code. If reality differs, change this file first.

### Summary
Sorts out the questions only others can answer, and goes through all earlier plans for what assumes one student on one PC. Then it adds official Canvas login behind the existing boundary, accounts with sessions, and one folder for each student on a rented server. It ends with the user's own data moved there as the first account. The inside of the app (facts, planner, messages, study) stays as it is.

### Questions for others
Not guessed here, and no legal conclusions are drawn. Each answer is written into `docs/results/11-gates.md` with its date and evidence.

| # | Question | Who answers | Who asks | Evidence needed | Blocks |
|---|---|---|---|---|---|
| Q1 | Which kind of key does the school give out, for whom (invited students only?), with which read permissions, until when? | School's Canvas admin | User | Written approval | Task 3 |
| Q2 | May files and texts by professors be stored on a rented server, and read by an AI? May a professor say no? | School | User | Written conditions | 11b, Task 1 |
| Q3 | Where may the data be, how long may it be kept, is there an agreement or security form to sign, and who can sign it? | School | User | The papers | Task 6 |
| Q4 | How does the school end it, how fast must data be gone then, and whom do we tell about a leak, within what time? | School | User | Written conditions, a contact | Task 4; 11b, Task 8 |
| Q5 | Does the school want AI study tools off for some courses (10c)? | School | User | Written conditions | 11b, Task 1 |
| Q6 | Does the API policy ask for a partnership subscription, also for a small pilot? Terms and cost? (S11-04) | Instructure | User | Signed or written terms | Stage 2 |
| Q7 | Is an hourly read by a server allowed? How are limits counted: for each student, key or school? | Instructure, school | User | Written answer | Task 6 |
| Q8 | How must AI use be disclosed, and may the AI run at another company? | Instructure, school | User | Written answer | 11b, Task 1 |
| Q9 | Which login is right at that time: "Log in with Canvas" or the planned user API keys? | Instructure | User | Current official docs | Task 3 |
| Q10 | May the service take calendar links and uploads from students, also after a school ended its approval? | School, Instructure | User | Written answer | Task 4. **Off until answered.** |
| Q11 | Which student-privacy laws and school rules apply, what is our role, and which duties follow (notice, consent, age, leaks)? (S11-24) | Someone qualified in this field | User | A written opinion | Stage 4 |
| Q12 | Should a company or insurance stand between the user and a claim? What must the terms of use say? | The same, or an insurer | User | A written opinion | Stage 5 |
| Q13 | What does everything cost? | Each provider | User | Written offers, for the measured use (below) | Stage 2, again after stage 3 |

**Costs without guessed prices.** One row each for: server, backup storage, domain, monitoring, AI, security review, qualified advice, Instructure, the user's own hours. Each has: price from an offer, unit (month, GB, 1 million tokens), measured units for each student, total for 1, 10 and 50 students. The app already stores what is needed: size of the data folder (01a), minutes and tokens of each AI job (02a), messages a day (05a). In stage 2 the units come from the PC version, after stage 3 from the server.

### User Story
As a student at an approved school, I want to log in the way I always do and find my deadlines, without a token and without anyone else seeing them.

### Problem -> Solution
The app knows one student, on one PC, with a token that Canvas forbids others to share -> the same app with official login, accounts, and a locked folder for each student.

### Metadata
- **Complexity**: XL in responsibility, Medium in code (about 30 small files)
- **Source PRD**: [docs/prd/11-other-students.md](../prd/11-other-students.md): S11-01 to S11-04, S11-10, and "Order", steps 1 to 3
- **Needs first**: Sections 0 to 8. Sections 9 and 10 are included if they are built.
- **Proves again**: PRD part 9 "Canvas access", "Where it runs" and "Number of users", now for real

### What Section 0 decides
| Result | What changes here |
|---|---|
| 0E: official login refused | Section 11 is dropped, or tried at another school |
| 0E: possible | Its conditions answer Q1 to Q5 in part |
| 0C, 0D | Nothing here. Both are decided anew for a server in 11b. |

### Readiness audit
Every earlier plan was read for five assumptions: one user, one PC, a local AI, ntfy, Tailscale. "Reopened" means that the plan was changed for it (SHARED, discrepancy log).

| Plan | What it assumes | Change needed | State |
|---|---|---|---|
| 00 | One student's token; private scoring set on the PC | Nothing moves to the server, above all not the scoring set: it holds real syllabi | Open |
| 01a | One `owner`, made at the first start and returned by `resolveOwner` | It reads the session. In service mode the first start makes no owner. | Open: Task 5 |
| 01a | Guard: `localhost`, Tailscale names, phone approved on the PC | A second set of guard rules | Open: Task 5 |
| 01a | One database file for everything | One folder for each student. `OwnerDb` stays the only door. | Open: Task 2 |
| 01a | Files were named by content only. Two students with the same slides would have shared one file, which PRD S11-22 forbids, and one student's clean-up (06a) would have deleted the other's. | The owner's id is part of the path | **Reopened** |
| 01a | It wasn't said that jobs run for each owner | Said now. How many at once: Task 6. | **Reopened** |
| 01a | Backups are unencrypted, on the same disk, and restore everything at once | Encrypted, for each student, elsewhere | Open: 11b, Task 5 |
| 01a | Export writes a folder on the PC. "Delete all" removes the key file and the logs of the whole app. | A ZIP to download; delete one student | Open: 11b, Task 5 |
| 01a | Windows startup task | A folder `ops/server/` | Open: Task 6 |
| 01b | Token pages, any Canvas address | No token route in service mode. Only approved schools' addresses. | Open: Task 3 |
| 01b | After a restart everything syncs at once | Slots, and a minute of its own for each student | Open: Task 6 |
| 02a | AI at one fixed local address, one model for the app | One more file beside `ollama-model.ts`; the address and model are the operator's | Open: 11b, Task 1 |
| 02a | One line for all AI calls, which didn't know whose they are. No limit for a student was possible without changing every caller. | `aiFor(db)` | **Reopened** |
| 02a | Files are read in a worker thread of the same process. A hole in a PDF reader would reach all students. | A process of its own, without data or network | Open: Task 6 |
| 02b | `schoolTimeZone` starts as the PC's zone | In service mode: the course's zone, else the browser's, confirmed as before | Open: Task 7 |
| 02b, 03a | Calendar links are pasted in | Technically fine, since `openPublicUrl` refuses private addresses. The permission is Q10. A personal calendar (03a) is the student's own choice, and stays. | Open |
| 02c | The first five syllabi take the AI a while | Ten students at once wait ten times as long. A fair line, and the page says so. | Open: 11b, Task 1 |
| 03b, 05b, 06, 08a | Words such as "Can't reach your PC", "on your PC" | One small list of words for the two ways of running | Open: Task 7 |
| 04a, 04b | A plan takes up to 500 ms, and nobody else is served meanwhile | Fine for ten. Measured in Task 6. | Open |
| 05a | ntfy.sh allows 250 messages a day **for each internet address**. A server has one for all students. Texts are readable for ntfy. | Another `Sender`. Rules, texts and outbox stay. | Open: 11b, Task 2 |
| 05b | Tailscale brings phone and PC together; links use the approved phone address | The public address of the service. `PhoneSetup` loses three steps. | Open: Task 7 |
| 05b, 10a | The copy on the phone belongs to the one student | On a shared browser the next student would see it. Bound to the account, deleted at sign-out. | Open: Task 5 |
| 06a | 4 GB for course files, checked against one disk | A maximum by the operator for each student, and 11b's disk alarm | Open: Task 6 |
| 06a | Search ranks by all pages in the database | With a folder for each student, only their own | Open: Task 2 |
| 06b, 07a, 07b | Nothing. Pure rules on the student's own rows. | - | Open |
| 08a | Nothing. The lists of actions hold no student data. | - | Open |
| 08b | `holdBackground` stops reading for everyone while one student chats | It counts for each student | Open: 11b, Task 1 |
| 09a, 09b | Nothing. Grades are the most private data, and lie in the student's folder. | - | Open |
| 10a, 10b | Nothing more than 05b and 06a | - | Open |
| 10c | Each student judges 50 questions before help opens | Judged once by the operator for the shared model | Open: 11b, Task 1 |

**The five roads of PRD part 9:**

| Road | Verdict |
|---|---|
| Canvas access | Open. One new file behind `CanvasLogin`. Nothing outside `src/server/canvas` changes, except that signing in now also makes the account. |
| Data without the API | Open in the code. Whether others may use it is Q10. |
| Where it runs | Open. Windows is only in `ops/windows`. |
| AI model | Open, and since the change above also with a limit for each student |
| Number of users | Reopened in three places: files, jobs, AI line |

**One road that was never promised:** another database engine. `OwnerDb` answers at once, and drivers of database servers answer later, so nearly every server function would change. Task 2 is built so that this isn't needed for a long time.

### Least access
The complete list of what the app reads, from the Section 0 plan, 01b, 02b and 09a. All are GET. Names of permissions: recheck at start.

| # | Data | Address under `/api/v1` | If the school refuses it |
|---|---|---|---|
| 1 | Who is logged in | `/users/self` | Impossible without it |
| 2 | Courses, term, syllabus text, the student's own totals | `/courses` | Impossible without it. Totals can be left out: 09a then can't compare. |
| 3 | Assignments and the student's own hand-in | `/courses/:id/assignments` | Impossible without it |
| 4 | Quiz times and attempts | `/courses/:id/quizzes` | "Blocked", as 02b already shows |
| 5 | Grade weights | `/courses/:id/assignment_groups` | The same. Weights from the syllabus. |
| 6 | Modules | `/courses/:id/modules`, `/courses/:id/modules/:id/items` | "Blocked": fewer slides matched |
| 7 | Files | `/courses/:id/files`, `/courses/:id/files/:id` | "Blocked": uploads |
| 8 | Pages | `/courses/:id/pages`, `/courses/:id/front_page` | "Blocked" |
| 9 | Announcements | `/announcements` | "Blocked": changes only from dates |
| 10 | Course calendar | `/calendar_events` | "Blocked" |

Never asked for: other students, rosters, groups, messages, discussions of others, anything that writes.

### UX Design
```
BEFORE                                 AFTER
 Connect Canvas                         Study assistant
 1 address [ school.instructure.com ]    Your school   [ School A      v ]
 2 token   [ ************* ]             [Log in with Canvas]
 3 expires [ 2027-01-25 ]                We read your courses, files, deadlines and
 [Check]                                 your own grades. We never change anything.
                                         What is stored, where, how long: [Read this]
SETTINGS, ACCOUNT
 School A, connected. Last sync 12 min ago
 Signed in on: this phone, a Windows PC    [Sign out]  [Sign out everywhere]
 Leave code: saved on Oct 5                [Make a new one]
 [Take my data]   [Delete everything]
```
| Touchpoint | Behavior |
|---|---|
| The school ended it | "Your school no longer allows this app to read Canvas, since Oct 5. Nothing new arrives. Your data is still here until Nov 4. [Take my data] [Delete everything]" |
| Canvas ended one student's login | "Canvas needs you to log in again. [Log in with Canvas]". All data stays. |
| Not invited | "This is a small test with invited students." Nothing is stored. |

### Mandatory Reading
[Part 01a](01-canvas-connection.plan.md#part-01a-foundation), all. [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection): CANVAS_BOUNDARY, Tasks 2, 3, 5, 7, 8, 10. [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents): AI_BOUNDARY, Task 2. [Part 05b](05-phone-and-briefs.plan.md#part-05b-the-app-on-the-phone): OFFLINE_COPY. [Section 0 plan](00-prove-the-risks.plan.md), endpoints and Task 1. [PRD](../PRD.md) parts 9, 11, 12, 15.

### External Documentation
Canvas facts come only from PRD part 15 and the Section 0 plan: several users need official login, nobody may be asked to paste a token, access lasts one hour and can be renewed, API use needs Instructure's authorization, AI use must be disclosed. **Everything else about Canvas in this plan is "recheck at start"**, and was not looked up.

Checked 2026-12-26:

| Topic | Source | Key takeaway |
|---|---|---|
| Login safety | [RFC 9700](https://www.rfc-editor.org/rfc/rfc9700.html) | One-time `state` bound to the browser, or PKCE if the other side is known to support it. PKCE is recommended for apps with a secret too. The return address must match exactly. An app that talks to **several** login servers must defend against mix-ups: compare the issuer, or use a return address of its own for each. |
| Sessions | [OWASP](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html) | Random id of at least 128 bits, stored as a hash, new after login, `__Host-` cookie with `Secure`, `HttpOnly`, `SameSite`. End on the server, after a time without use and after a fixed time (at most 30 days at the lowest level it quotes). |
| SQLite on a server | [When to use](https://www.sqlite.org/whentouse.html) | A server with one database for each user is a described use. One writer at a time for each file. Change when many must write at once and can't take turns, or when the data is across a network from the app. |
| SQLite's log mode | [WAL](https://www.sqlite.org/wal.html) | **Doesn't work on a network drive.** All processes must be on one computer. |

No new library in this plan.

### Patterns to Mirror
From the earlier plans, planned and not yet real code: all of 01a, CANVAS_BOUNDARY (01b), AI_BOUNDARY (02a), OFFLINE_COPY (05b). This plan adds three, also **planned, not yet real code**.

#### STUDENT_FOLDER
```
<STUDY_HOME>                      local, encrypted disk. Never a network drive.
  service/service.db              schools, accounts, sessions, counts. No course data, no names of students.
  students/<owner id>/            exactly one STUDY_HOME of 01a: data/app.db, data/files/, exports/
  logs/                           account ids only
<STUDY_KEY_FILE>                  on another path, never in a backup of the data
```
```ts
// src/server/service/students.ts - the only code that knows there is more than one folder
export function openStudent(ownerId: string): OwnerDb;                     // opens and keeps it. Unknown id: not_found.
export function forEachStudent(work: (db: OwnerDb) => Promise<void>): Promise<void>;   // one that fails doesn't stop the others
```
`service.db` is opened with the same `OwnerDb`, with the fixed owner `service`. So migrations, secrets and the table test of 01a work for it unchanged.

#### SERVICE_TABLES
```sql
-- src/server/service/migrations/0001-service.sql. owner_id is always 'service'; keys as in 01a, shortened here.
school      (id, label, canvas_origin UNIQUE, client_id, status, approved_until, keep_days, ended_at)   -- approved | paused | ended
account     (student_id, school_id, canvas_user_id, status, created_at, last_seen_on, UNIQUE (school_id, canvas_user_id))
            -- status: unclaimed | active | paused | leaving. student_id is the owner id of the folder.
invite      (code_hash, school_id, expires_at, used_at)
sign_in     (state_hash, school_id, verifier, invite_hash, expires_at, used_at)   -- 10 minutes, once. The invite has to survive the trip to Canvas.
session     (id_hash, student_id, device, created_at, last_used_at, signed_in_at, ends_at)
leave_code  (student_id, code_hash, made_at)
```
The school's client secret is stored with `saveSecret`, the student's renewal value with `saveSecret` **in the student's own database**.

#### OFFICIAL_LOGIN
```ts
// src/server/canvas/official-login.ts - the second CanvasLogin of 01b. sync.ts, client.ts and everything above don't change.
export function officialLogin(db: OwnerDb, school: SchoolLogin, now: () => Date): CanvasLogin;   // kind: "official_login"
export interface SchoolLogin { origin: string; clientId: string; clientSecret: Secret; permissions: readonly string[] }
```

### Files to Change
| File | Action | Justification |
|---|---|---|
| `docs/results/11-gates.md` | CREATE | Gates, answers, costs. Aliases only. |
| `src/server/canvas/`: `official-login.ts`, `permissions.ts`; `connect.ts`, `address.ts` | CREATE; UPDATE | Real login; approved schools only |
| `src/server/service/`: `students.ts`, `schools.ts`, `accounts.ts`, `sign-in.ts`, `sessions.ts`, `leave-code.ts`, `slots.ts`, `import-student.ts`, `cli.ts`, `routes.ts`, `migrations/0001-service.sql` | CREATE | Accounts. Loaded only in service mode. |
| `src/server/core/`: `config.ts`, `access-guard.ts`, `jobs.ts`, `http.ts`; `src/server/app.ts`; `src/server/documents/extract.ts` | UPDATE | `STUDY_MODE` (`pc`, `service`), `STUDY_PUBLIC_ADDRESS`; second guard; slots; reading process |
| `src/shared/canvas/connection-state.ts`, `src/shared/words-for-mode.ts` | UPDATE; CREATE | Two new cases; words for PC and service |
| `src/web/service/`: `SignInPage.tsx`, `AccountPage.tsx`; `src/web/service-worker.ts` | CREATE; UPDATE | Screens; copy bound to the account |
| `ops/server/` | CREATE | Start, restart, proxy, firewall |
| `tests/support/`: `fake-canvas/`, `make-test-app.ts`; `tests/server/service/` | UPDATE; CREATE | Login pages in the fake; service mode |

### NOT Building
- Anything in 11b: AI on the server, a new sender, monitoring, export and deletion, the review, the pilot.
- Passwords, email login, Google login. Our own login screen would be one more secret to lose.
- A screen for schools or professors, several operators with roles, payments.
- Sharing anything between students, not even a file both have.
- PostgreSQL, containers in a cluster, a second server.

### Step-by-Step Tasks

#### 11a, Task 1: Recheck and decide (S11-04, stages 1 and 2)
- **ACTION**: Fill `docs/results/11-gates.md`: gates, Q1 to Q13, costs, and this list. No code.
- **IMPLEMENT**, recheck at start, read by the user in a browser: tokens and their planned replacement; the policy's text, also about AI and servers; how login, renewal and **ending** an access work; names of read permissions, and whether extra parts of an answer (`include[]`) need their own; whether a renewal value changes with each use and how long it lasts; support for PKCE and issuer; whether `/users/self` gives the same id with a token and with official login; the ten addresses above.
- **GOTCHA**: the policy's section 3(j) also covers Canvas's documentation (Section 0 plan). An AI assistant doesn't fetch it, unless the written terms allow that.
- **VALIDATE**: every row has a date and evidence, or the word "open". An open row that blocks a task stops that task. The user writes "go on" or "stop" under stage 2.

#### 11a, Task 2: One folder for each student (S11-10, separation)
- **ACTION**: Build `students.ts`, `service.db` and service mode in `config.ts`.
- **MIRROR**: STUDENT_FOLDER, REPOSITORY_PATTERN, MIGRATION_PATTERN
- **Why not one shared database:**

| | One for all | One for each |
|---|---|---|
| A query that forgets the owner | Shows other students' rows | Finds only the student's own |
| Export, delete, restore of one student | A script over about 50 tables, and old backups keep all | One folder |
| Writing at the same moment | One writer for the whole service | One for each student |
| Search ranking (06a) | Mixes all students' pages | Own pages |
| Cost | - | Migrations run once for each file |

- The owner column and `:ownerId` stay. They are the second lock.
- **IMPLEMENT**: at start, each student's database is migrated by itself, after a copy (01a). If one fails, that account becomes `paused`, the operator is told, and all others start.
- **Tried** on this PC with throwaway code: 50 databases open in one process, 0.3 s to create, 12 small reads in each 10 ms together, a clean copy of a 2 MB one 11 ms, about 120 MB of memory.
- **When SQLite is too small**, measured by 11b's monitoring, not felt: the app answers other requests more than 200 ms late in 1 of 20 cases over a day; or one round of syncs doesn't finish within the hour; or one computer is not enough. Then, in this order: move reading and planning into processes of their own; move whole student folders to a second server, each student living on exactly one; only then a database server, as a project of its own.
- **GOTCHA**: hosts often offer network drives as the default. WAL needs a real local disk.
- **VALIDATE**: 01a's and 01b's tests in both modes (`makeTestApp({ mode })`); an owner id that is no UUID, or `../x`, never becomes a path; one broken database among three; the table test for `service.db`.

#### 11a, Task 3: Log in with Canvas (S11-01, S11-03)
- **ACTION**: Build `permissions.ts`, `schools.ts`, `sign-in.ts`, `official-login.ts`. Move what is general from `simulated-official-login.ts`.
- **MIRROR**: OFFICIAL_LOGIN, CANVAS_BOUNDARY
- **What the real one adds to the simulated one** (which has only a one-hour access and a renewal): the student's trip to Canvas and back, the school's client id and secret, asking for permissions, storing the renewal value encrypted, one renewal at a time, ending the access, several schools, and errors of real servers.
- **IMPLEMENT**, the trip:
```
POST /api/sign-in { schoolId, invite? }   school must be approved. New state and PKCE verifier (32 random bytes each), 10 minutes.
                                          cookie __Host-sign-in binds it to this browser. Answer: the address at the school's Canvas.
at Canvas                                 the student logs in there and agrees. We never see a password.
GET  /sign-in/done/<schoolId>?code&state  the state fits this browser and this school, is new and unused. Otherwise: "Please start again."
  server to server                        code + client secret + verifier -> access and renewal value
  who?                                    /users/self -> (school, canvas id) -> account
    active or unclaimed                   save the renewal value in the student's database, new session, 303 to /
    unknown, with a good invite           new folder, account, session
    unknown, without                      end the access at Canvas, keep nothing
```
- **IMPLEMENT**: this return address is the **only GET that changes something** (01a forbids it otherwise). It is named in `architecture.test.ts`, and is safe through the one-time state. Each school has its own return address, which is also the defense against mix-ups.
- **IMPLEMENT**: PKCE is sent only if the recheck shows that Canvas supports it. The state is always checked.
- **IMPLEMENT**, least access: `permissions.ts` maps each address in `endpoints.ts` to one permission. A test fails if one side has an entry the other lacks. A new endpoint in a later section therefore needs a new "yes" by the school.
- **IMPLEMENT**, several schools: a row in `school`, added by the operator with `npm run service -- add-school`, never by a student. `normalizeAddress` accepts only these origins in service mode, so nobody can make the server call another address. Each school has its own approval, secret, end date and `keep_days`.
- **IMPLEMENT**: in service mode the token routes and pages of 01b don't exist. A test sends a token to every route and finds it nowhere.
- **GOTCHA**: code, state and answers of the login never reach a log. The proxy's access log must leave out what follows `?` on this address.
- **VALIDATE**: the fake Canvas gets a login page and an exchange. A state used twice, too old, from another browser, for another school; a code used twice; [Cancel] at Canvas; the same canvas id at two schools (two accounts); `describeForEachLogin` with the real implementation in place of the simulated one.

#### 11a, Task 4: Renewing, and when it ends (S11-02)
- **ACTION**: Finish `official-login.ts`; extend `connection-state.ts`.
- **MIRROR**: CanvasLogin (`getAccess`, `renewAfterRefusal`)
- **IMPLEMENT**: `getAccess` renews when under 5 minutes are left. One renewal at a time for each student: others wait for it, because the renewal value may change with each use. The new value is saved before the access is used.

| What Canvas answers to a renewal | State | What happens |
|---|---|---|
| Works | working | - |
| Not reachable, 5xx | offline | Next round. Never "removed". |
| This student's renewal is refused | expired | "Canvas needs you to log in again". Syncs of this student stop. |
| Our client is refused, or 3 students of a school and at least half of those tried fail within an hour | blocked | The school becomes `paused` by itself, no more calls to it, operator alerted. **The operator** finds out and sets `ended` or `approved`. |

- **IMPLEMENT**, when a school has ended: students are told in the app and by one message, with the date after which data is deleted (`keep_days`, 30 unless Q4 says less), and again 7 days before. Until then everything stays readable for students who are still signed in. A session that ends (Task 5) can't be renewed without the school, and then only the leave code is left. Calendar link and uploads are offered only if Q10 says yes.
- **IMPLEMENT**, the leave code. Without the school there is no login, but S11-21 promises that students can take and delete their data. So setup shows one code, once: 128 random bits as 26 letters and digits, stored as a hash. It opens a page with only [Take my data] and [Delete everything]. At most 5 tries an hour for each address.
- **GOTCHA**: a school's own maintenance can look like the end. That is why code only pauses.
- **VALIDATE**: each row with the fake; two syncs that renew at the same moment (one renewal); a crash between renewal and save (log in again, no data lost); leave code right, wrong, used after deletion; a paused school that comes back continues without duplicates.

#### 11a, Task 5: Accounts, sessions and the guard
- **ACTION**: Build `accounts.ts`, `sessions.ts`, `leave-code.ts`, the service rules in `access-guard.ts`, `AccountPage.tsx`; update `service-worker.ts`.
- **IMPLEMENT**, a session: 32 random bytes in the cookie `__Host-session` (`Secure`, `HttpOnly`, `SameSite=Lax`, `Path=/`), only its SHA-256 in the database. New at every sign-in. It ends after 14 days without use, after 30 days in any case, on [Sign out], on [Sign out everywhere], and when the account is paused.
- **Why `Lax`**: a tapped message opens the app from outside. With `Strict` the student would look signed out. Changes are protected by the `Origin` and JSON rules of 01a, which stay.
- **IMPLEMENT**: `resolveOwner(request)`: cookie, session, account `active`, owner id, `openStudent`. Anything missing: `signed_out` (401, a new `ErrorCode`), and the page shows the login. Taking or deleting data needs a sign-in within the last 10 minutes, or the leave code.
- **IMPLEMENT**, the guard in service mode:

| Check | Refuses |
|---|---|
| `Host` is `STUDY_PUBLIC_ADDRESS` | Other names, direct visits by address |
| A session, except for the app's own files (no data in them), the login page, its two routes, the leave code, the notice and the short health answer | Everyone else. This list is closed and tested. |
| Not GET or HEAD: `Origin` is our address, body is JSON (uploads as in 02c and 06a) | Other websites |
| Any `Tailscale-` header is ignored | A made-up identity |
| More than 300 requests a minute for a session, 10 sign-ins in 10 minutes for an address | Hammering |

- **IMPLEMENT**, the copy on the device (05b, 10a): it carries the account id. Another account signs in, or [Sign out]: it is deleted first. 401 shows the login and never the old copy. Without a connection the copy is shown as before.
- **GOTCHA**: a whole dorm may share one internet address. That is why the sign-in limit is loose, and state and code do the real work.
- **VALIDATE**: a table test of the guard; a stolen cookie after [Sign out everywhere]; a session id in no log and no database; ana signs out and ben signs in on the same browser, offline too; the PC mode's guard tests unchanged.

#### 11a, Task 6: The server (S11-10)
- **ACTION**: Write `ops/server/`, `slots.ts`, and the reading process.
- **IMPLEMENT**, what the server must have; the offer is chosen in stage 2 by Q3 and these lines, no name is fixed here: a place Q3 allows; a local encrypted disk; its firewall open for HTTPS only; Node 26; automatic security updates; login for the operator with a key and a second factor; its own user for the app without admin rights.
- **IMPLEMENT**: the app listens on `127.0.0.1` as before. A proxy in front does HTTPS and renews the certificate. The app starts with the server and again after a crash. `STUDY_KEY_FILE` lies outside `STUDY_HOME`, readable only for the app. A new version: copy, migrate, start, health check, otherwise back to the copy.
- **IMPLEMENT**, `slots.ts`: jobs run for each student (01a). At most 4 syncs at the same time in all, 1 for each student (01b's rule), and as many for a school as Q7 allows. Each student has a minute of their own in the hour, from their id, so 50 syncs don't start together. After a restart the waiting ones use the same slots, longest wait first.
- **IMPLEMENT**, reading files: `extract.ts` starts a process instead of a thread, under a user that can read no student folder and has no network. The file goes in, text comes out, with 02a's limits. Two at a time.
- **IMPLEMENT**: `materialSpaceMb` is set by the operator. A student sees it but can't raise it.
- **GOTCHA**: a job that hangs for one student must not hold a slot forever: 10 minutes, then it counts as failed.
- **VALIDATE**: 20 made-up students on the fake: never over the slots, all synced within the hour, one that hangs, a restart in the middle; the reading process can't open a student's file or an address (tried from inside it); from outside, only HTTPS answers. By hand: restart the server, and pull a version back.

#### 11a, Task 7: Words and small assumptions
- **ACTION**: Build `words-for-mode.ts`; go through the audit's rows marked Task 7.
- **IMPLEMENT**: "Can't reach your PC" becomes "Can't reach the service. [Status]"; "On your PC" becomes "Your own file"; 05a's "Is your PC on?" becomes "We are looking into it" in service mode; `PhoneSetup` starts at the home screen step; message links use `STUDY_PUBLIC_ADDRESS`; `schoolTimeZone` starts from the course, else the browser.
- **VALIDATE**: a test opens every screen in service mode and finds neither "PC" nor "Tailscale" nor "token".

#### 11a, Task 8: The user moves in first
- **ACTION**: Build `import-student.ts`: `npm run service -- import-student --backup <folder> --school <id>`.
- **MIRROR**: 01a, Task 9 (restore into a clean folder)
- **IMPLEMENT**:
```
1 PC       [Back up now]. Backups hold no token (01a).
2 server   restore it into students/<the same owner id>/. The account is "unclaimed", with the Canvas address and
           person id that the backup's connection holds.
3 server   compare: every table but secret is equal, every file has its hash
4 user     logs in with Canvas. Same school and same person: the account is theirs. Anyone else can never claim it.
5 server   the connection changes its kind, its source stays. The first sync adds nothing twice.
6 PC       ops/windows/uninstall.ps1. Two running copies would both plan and both send messages.
7 user     deletes the token in Canvas. The PC's data stays 30 days as the way back.
```
- **IMPLEMENT**, the way back: a backup of a student's folder is an ordinary 01a backup, so `npm run restore` opens it on a PC. This also shows that a student's data can really leave.
- **GOTCHA**: if the recheck shows that the person id differs between token and official login, step 4 needs another proof: the user, as operator, claims it by hand, with an activity entry.
- **GOTCHA**: `aiModel` and similar settings of the PC are ignored in service mode.
- **VALIDATE**: the whole list with made-up data, there and back; a login by another person; a backup without a Canvas connection (refused with words). **Then two weeks of real use by the user alone**: each PRD part 12 measure at least as good as on the PC, every hour spent on the server written down, costs filled in from real use. Then the user decides about stage 4.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S11-01 official login, only the read access used | 3 | `permissions.ts` equals `endpoints.ts`, sign-in stories |
| S11-02 renew, explain when the school removes it | 4 | Renewal table |
| S11-03 more than one school | 3 | Same canvas id at two schools |
| S11-04 what Instructure requires | 1 | Q6 to Q9 with evidence |
| S11-10 host it, using the move of Section 1 | 2, 6, 8 | There and back |
| S11-22 separation (storage half) | 2, 5 | Both modes; the rest in 11b |
| Order 1, 2 approval, costs, stop | 1 | `11-gates.md` |
| Order 3 server, user the only student | 8 | Two weeks |
| Part 9: Canvas access | 3 | `describeForEachLogin` with the real login |
| Part 9: where it runs | 8 | 01a's proof, PC to server and back |
| Part 9: number of users | 2, 5 | Two-owner tests in service mode |
| S11-11 to S11-13, S11-20 to S11-31, "Done when" | [11b](#part-11b-running-it-privacy-and-the-pilot) | Trace table there |

Section 11 has no L items.

### Validation Commands
As in [part 01a](01-canvas-connection.plan.md#part-01a-foundation): `npm run check`, `npm test`, `npm run build`, `npm run test:e2e`, `npm audit --omit=dev`. All tests run in both modes. No test contacts a real Canvas.

`architecture.test.ts` also fails if code outside `src/server/service` names a folder of students, if `src/server/service` is imported anywhere but in `app.ts` (which hands its functions, such as `mayUseAi`, to the other areas), or if a GET route other than the return address changes the database.

### Acceptance Criteria
- [ ] Every gate and question has written evidence, and the user wrote "go on" after stage 2
- [ ] Every trace row passes, in PC mode and in service mode
- [ ] Every audit row with "Task" is done, and the user's data went to the server and back without a difference
- [ ] Two weeks of use by the user alone are written down

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Canvas's login or rules changed | High | High | Task 1 first. One file knows the login. |
| The school's approval is withdrawn | Medium | High | Pause, words, leave code, deletion date |
| Running a server costs more evenings than expected | High | High | Hours are written down in stage 3, before anyone depends on it |
| The key file is lost with the server | Low | Medium | Students log in again. No other data needs it. Backups have a key of their own, kept in two places (11b). |
| One student's data is opened under another's session | Low | High | Folder, owner column, tests, outside review |

### Notes
- **Unverified**: how many students one small server carries. Task 6 and stage 3 measure it.
- **Confidence**: 8 out of 10 for folders, sessions and the move. 5 out of 10 for the login details, which depend on what Canvas offers at that time.

## Part 11b: Running it, privacy and the pilot
**Starts only after stage 3 of [part 11a](#part-11a-approval-official-login-and-the-move-to-a-server)**: the gates hold, the user has lived on the server alone for two weeks, and has written "go on". The same warning holds: this plan will be old when it starts. Its lines marked "recheck at start" come first.

### Summary
Makes the server fit for other people: a limit for the AI, messages that don't share one ntfy limit, alerts, a status page, help, backups, export and deletion by the student, and a logged way for the operator to look at data. Then an outside security review, a plan for a leak, and a pilot with 5 to 10 invited students. It ends with a decision, and "close it" is one of the good answers.

### User Story
As an invited student, I want help with my semester from a service that says what it stores, works when I need it, and lets me leave with everything.

### Problem -> Solution
A server that works for its builder -> a service with limits, alerts, exits, and a second pair of eyes before anyone else's data is on it.

### Metadata
- **Complexity**: Large. Half of the work is not code.
- **Source PRD**: [docs/prd/11-other-students.md](../prd/11-other-students.md): S11-11 to S11-13, S11-20 to S11-26, S11-30, S11-31, and "Order", steps 4 to 6
- **Needs first**: 11a complete. Plans 02a, 02c, 05a, 08b, 10c for what is changed here.
- **Proves again**: PRD part 9 "AI model", for a model that isn't on the PC

### UX Design
```
BEFORE (user alone)                    AFTER, a new student, under 5 minutes
 The user knows what it does,           1 [invite link]  What is stored, where, how long,
 pays for it, and repairs it.             who runs it, what AI does      [Go on]
                                        2 [Log in with Canvas]  (at Canvas: [Authorize])
                                        3 Your courses  [x] Bio  [x] Stats  [ ] Old club   [OK]
                                        4 TODAY. 14 deadlines found in 2 courses.
                                          Next: Stats HW 3, Thu 11:59 PM
                                          Still reading 2 syllabi. It gets better by itself.
                                          Save your leave code: K7QF-...   [Copy] [Saved]
                                          Later: [Messages on this phone] [AI: off, read more]
```
| Touchpoint | Behavior |
|---|---|
| AI limit reached | "This month's AI reading is used up. It starts again on Nov 1. Everything else works." Fields that AI would fill can be typed, as in 02c. |
| The service is down | The phone shows its kept copy with its age (05b) and "Can't reach the service. [Status]. Canvas always has your deadlines." |
| Operator looked at data | Activity: "Nov 3, 4:10 PM. The operator opened your data. Reason: 'Wrong deadline, help request 12'." |
| [Delete everything] | What will go, what stays for how long, [Take my data first], then the word DELETE is typed |

### Mandatory Reading
[Part 11a](#part-11a-approval-official-login-and-the-move-to-a-server), all. [Part 01a](01-canvas-connection.plan.md#part-01a-foundation): Tasks 8 and 9 (backup, restore, export, delete). [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents): AI_BOUNDARY, Tasks 5, 6, 8. [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages): `Sender`, `QUEUE_AHEAD`, the outbox. [Part 08b](08-chat.plan.md#part-08b-chat-that-explains-fast-and-safe): `holdBackground`. [Part 10c](10-study-mode.plan.md#part-10c-study-help-from-the-ai): Tasks 1 and 5. [PRD](../PRD.md) parts 8, 11, 12.

### External Documentation
Checked 2026-12-26. The rest is "recheck at start".

| Topic | Source | Key takeaway |
|---|---|---|
| Push messages, content | [RFC 8291](https://www.rfc-editor.org/rfc/rfc8291.html) | Encrypted for the browser. The push company can't read it, but sees which server writes to which device, when, and how long the text is. About 3,990 bytes at most. |
| Push messages, sending | [RFC 8030](https://www.rfc-editor.org/rfc/rfc8030.html) | **No guarantee of delivery.** `TTL` ends a late message, `Topic` replaces a waiting one, 404 means the device's subscription is over. |
| Push on an iPhone | [WebKit](https://webkit.org/blog/13878/web-push-for-web-apps-on-ios-and-ipados/) | From iOS 16.4, only for an app on the home screen, and the question must follow a tap |
| `web-push` 4.0.0 | [npm](https://registry.npmjs.org/web-push/latest) | License MPL-2.0. Encrypting by hand is no place for own code. |
| `yazl` 3.3.1 | [npm](https://registry.npmjs.org/yazl/latest) | License MIT, one small dependency. Node writes no ZIP files itself. |

### Patterns to Mirror
Planned, not yet real code: STUDENT_FOLDER, SERVICE_TABLES (11a), AI_BOUNDARY (02a), `Sender` (05a), all of 01a. New here, also **planned**:

#### SERVICE_TABLES_2
```sql
-- 0002-running.sql, in service.db. No titles, no course names, no text from Canvas in any of them.
ai_use       (student_id, on_day, part, calls, tokens_in, tokens_out)     -- part: reading | asking
school_rule  (school_id, course_external_id, kind)                        -- kind: ai_study_off. Course NULL: the whole school.
sync_result  (student_id, at, outcome, seconds)                           -- 30 days
help_request (id, student_id, at, text, details, answer, answered_at)     -- the student wrote it, and sees it all
operator_look(id, student_id, at, reason, ended_at)
deleted      (student_id, at)                                             -- a random id only, 30 days, so that no restore brings anyone back
gate_pass    (kind, made_with, at, points)                                -- 10c, judged once
```

#### AI_FOR_A_STUDENT
```ts
// aiFor(db) of 02a knows whose call it is. In service mode it asks first:
export function mayUseAi(studentId: string, part: "reading" | "asking", now: Date): "yes" | "limit_reached" | "switched_off";
// Not "yes": the job answers { outcome: "waiting", status }, as when Ollama is off today. AiStatus gets both words.
```

### Files to Change
| File | Action | Justification |
|---|---|---|
| `src/server/ai/`: `cloud-model.ts` (name of the provider), `ai-queue.ts`, `ai-model.ts` | CREATE; UPDATE | Another `AiModel`; fair line; two statuses |
| `src/server/service/`: `ai-limits.ts`, `watch.ts`, `help.ts`, `take-data.ts`, `leave.ts`, `look.ts`, `lock.ts`, `far-backup.ts`, `pilot-numbers.ts`, `migrations/0002-running.sql` | CREATE | This plan |
| `src/server/notify/web-push-sender.ts`; `src/web/service-worker.ts` | CREATE; UPDATE | Another `Sender`; shows the message |
| `src/server/canvas/sync.ts`; `src/server/study/` (`mayHelp`, `isGateOpen`) | UPDATE | First sync in two rounds; school rules, `gate_pass` |
| `src/web/service/`: `NoticePage.tsx`, `StartPage.tsx`, `HelpPage.tsx`, `LeavePage.tsx`, `AiConsent.tsx` | CREATE | Screens |
| `ops/status/`, `ops/server/` | CREATE; UPDATE | Status page, on another host; restore script |
| `docs/service/`: `notice.md`, `leak-plan.md`, `review-scope.md`, `pilot.md` | CREATE | Read by people. The app shows `notice.md`. |

### NOT Building
- A screen where the operator browses students. There is only the command of Task 7.
- Payments, plans, advertising, statistics tools of other companies, any use of student data to train a model.
- Sharing between students, a marketplace, an app store version.
- A help desk, live chat, phone support.
- Automatic moving to a second server.

### Step-by-Step Tasks

#### 11b, Task 1: The AI, its place and its limit (S11-11; Q2, Q5, Q7, Q8, Q13)
- **ACTION**: Decide with the table, then build `ai-limits.ts` and, if needed, one `AiModel` file.

| | A. Own model on the server | B. A company's model | C. None |
|---|---|---|---|
| What leaves the server | Nothing | Syllabus text, slides' text, the student's questions | Nothing |
| Who pays | Hosting, a fixed sum. Needs a graphics card, or patience. | For each text, grows with use | - |
| To find out first | Offer for such a server (Q13); seconds for one syllabus, **measured** there | Written terms: no training on it, how long it is kept, where; whether the school allows it (Q2, Q8) | Whether students still find it useful |
| Works without a "yes" by the student | Yes, said in the notice | **No.** PRD part 11: only if the student turns it on, after reading what is sent | - |

- **IMPLEMENT**, before either: the chosen model runs through `npm run score` (02a, Task 8) and passes the same bar as the local one. The scoring runs on the user's PC with their own syllabi. The set never goes to the server.
- **IMPLEMENT**, B: `getStatus` is `ready` only with the operator's key, the student's consent, and room in the limit. The consent text names the company and shows a real example of what is sent. Off again: at once, and waiting calls are dropped.
- **IMPLEMENT**, the limit, counted in tokens, since prices change. The user's monthly amount and the offer give the monthly number of tokens, **M**. Seats are **S**.
```
share of one student            = M / S, never lent to others
  first 60 % of it  "reading"     syllabi, class changes
  the other 40 %    "asking"      explanations, summaries, questions
Made-up example: M = 30 million, S = 10  ->  3 million each: 1.8 for reading, 1.2 for asking.
All ten use everything: 10 x 3 = 30 million. So the bill can't pass the amount.
```
- Counted **before** a call with the size of the text plus the longest allowed answer, corrected afterwards with `promptTokens` and `answerTokens`. Otherwise ten calls at once would pass the limit together.
- At 80 % of M the operator is told. A second, hard limit is set at the provider, if it has one.
- **IMPLEMENT**, the line: "now" before "background" as in 02a, and within each the students take turns, one call each. For A one call at a time, for B up to 4, never two of one student. `holdBackground` (08b) holds only that student's own reading. The page says "3 texts are before yours", not a time.
- **IMPLEMENT**, 10c: `isGateOpen` reads `gate_pass`, judged once by the operator with their own courses for the shared model. `mayHelp` gets a first row: a `school_rule` for the course or school says no. The student sees "Your school switched this off", and can't switch it on.
- **GOTCHA**: model, address and key are the operator's settings. The student's `aiModel` setting has no effect in service mode, and no page shows it.
- **VALIDATE**: ten calls at once at the edge of a limit; reading used up while asking still works; two students, one with 50 waiting texts (the other waits for at most one call); consent taken back in the middle; every page of 02 to 10 with `limit_reached`; a log line holds no text.

#### 11b, Task 2: Messages (from the audit, 05a)
- **ACTION**: Build `web-push-sender.ts` behind `Sender`. 05a's rules, texts, limits and outbox stay.
- **Why not ntfy**: its 250 messages a day are for one internet address, so for all students together. Replacing a waiting text counts too, and 05a holds back only above 150 calls a day for one student. Two busy students could pass the limit. And ntfy can read the texts.
- **IMPLEMENT**: the student taps [Messages on this phone], the browser asks, and the device's subscription is saved in the student's own database. Several devices are possible. Then one test message, as in 05a, Task 8.
- **IMPLEMENT**: this sender can't plan ahead, so waiting messages stay in our outbox (`QUEUE_AHEAD` is 0), and a job sends them in their minute. `put` with the same id replaces, `cancel` deletes, `lookUp` answers from our own table. `Topic` is a hash of the message id, `TTL` the time until the message would be wrong, at most 12 hours.
- **IMPLEMENT**: 404 or 410 deletes the subscription. No device left: the app says so on Today. Push addresses come from the browser, so only hosts of known push companies are called, with the address rules of `openPublicUrl` (01b, Task 2).
- **GOTCHA**: when the server is down, nothing is sent, unlike ntfy's 48 hours. After a restart, late messages follow 05a's rule for a PC that was off.
- **GOTCHA**: a lock screen shows the text to anyone. 05a's rule stays: no grades, no absences.
- Whether iPhones show the message's buttons is unverified. Each message must work with only a tap on it.
- **VALIDATE**: 05a's tests with both senders; an expired device; two students on one phone after sign-out (the old subscription is removed first); one real iPhone and one Android, app closed, for a day.

#### 11b, Task 3: Alerts and the status page (S11-12)
- **ACTION**: Build `watch.ts` and `ops/status/`.
- **IMPLEMENT**, two directions, because a dead server can't report itself: an outside service asks `/health` every minute, and the app calls an outside address after each round of jobs. If the call is missing for 15 minutes, that service alarms. Which service: Q13. It learns nothing about students.

| Alert to the operator | When | How fast |
|---|---|---|
| Not reachable | 3 failed checks in a row | At once, also at night |
| Syncs fail widely | In one hour at least 3 students (or all, if a school has fewer) **and** at least 20 % of those tried | At once |
| A school refuses our key | 11a, Task 4 | At once |
| Messages fail | More than 10 % of an hour's messages, at least 3 | At once |
| Far backup older than 26 hours, or a restore test failed | Daily | Morning |
| Disk over 80 %, AI at 80 %, server busy (11a, Task 2), certificate under 14 days | Daily | Morning |
| One student's sync fails for 24 hours | Daily | Morning. The student was told by 05a already. |

- Check of the second row: 10 students, 2 fail: no. 3 fail: 30 %, yes. 50 students, 3 fail: 6 %, no. 10 fail: 20 %, yes.
- **IMPLEMENT**: alerts go through the user's own channel (ntfy, as today), with numbers and account ids, never names or titles. The same alert again after 4 hours at the earliest.
- **IMPLEMENT**, the status page: a plain page **on another host** than the app. Four lines: app, Canvas sync for each school (by label), messages, AI. Each: works, trouble, down, since when. The outside service fills in "app"; the app sends the other three. A note by the operator in plain words. Old troubles stay for 90 days. No numbers of students.
- **GOTCHA**: when Canvas itself is down, the page must say so, or students write to the operator about it.
- **VALIDATE**: stop the app: an alert within 5 minutes and "down" on the page; the fake Canvas fails for 3 of 10; numbers of the table; a search of the page and of all alerts for a made-up student's name and course finds nothing.

#### 11b, Task 4: Help (S11-13)
- **ACTION**: Build `help.ts` and `HelpPage.tsx`.
- **IMPLEMENT**: [Help] on every page: answers to the ten things most likely to go wrong, then a form. The form shows word for word what is added: version, page, time, last sync's outcome. The box is off by default, and shows no course data. A screenshot is never made by itself.
- **IMPLEMENT**: the answer appears in the app, with one message "There is an answer to your question". The promise on the page is the one the user chose in decision 4, for example "within a day, in finals week within 6 hours". Help requests are deleted 90 days after the answer.
- **IMPLEMENT**: the status page names the way to get help without logging in. Nobody is asked for a password, code or token, and the page says that nobody ever will.
- **IMPLEMENT**: a wrong date reported here goes first. The operator tells all students of that course type if the cause is general, without naming anyone.
- **VALIDATE**: a request, its answer, its deletion with the account; a request while Canvas login is broken; a text with code in it is shown as text.

#### 11b, Task 5: Take it, delete it, restore it (S11-21; "Done when" 3)
- **ACTION**: Build `take-data.ts`, `leave.ts`, `far-backup.ts`.
- **IMPLEMENT**, [Take my data]: 01a's export as one ZIP, written straight to the browser and never stored on the server: the readable files, all originals, a page `README.html` that opens without the app, and the student's `app.db` without its `secret` table, so that the PC version can open it. No one has to approve it.
- **IMPLEMENT**, [Delete everything], in this order, each step safe to repeat after a crash:
```
1 account "leaving", all sessions ended, jobs and waiting messages of this student stopped
2 access ended at Canvas (recheck at start how). If Canvas doesn't answer: tried for 24 hours, the renewal value is kept only for that
3 the student's folder deleted, with exports and copies from before updates
4 rows in service.db: account, sessions, leave code, AI use, sync results, help requests. operator_look stays 1 year, only with the random id. The notice says so.
5 the far backups of this student deleted
6 one row in "deleted". The page: "Done. The last protected copies disappear by Nov 18."
```
- **IMPLEMENT**, far backups: each night one encrypted file for each student (`VACUUM INTO` and files, 01a), and one for `service.db`, at another company or place than the server (Q3). The server may write and mark as deleted, but the storage keeps deleted versions for 7 days more, so that a break-in can't destroy all backups. A student's files are kept 14 days and are marked at once by [Delete everything]: gone after 7. `service.db`, which still names the account, is kept 7 days, plus 7: gone after 14. Copies of `service.db` on the server itself (01a: before each update, the newest 14) are deleted after 7 days here, since counting them could keep an old one for months. **So everything is gone 14 days after [Delete everything]**, and the notice says exactly this. If Q4 asks for less, the number changes there and here.
- **IMPLEMENT**: one backup key for the service. It is on the server and in the user's password manager. Without the second copy a dead server would mean dead backups.
- **IMPLEMENT**, restore: one student or all, by a command. It reads `deleted` first and leaves those out. Every month a restore of the newest backup into an empty place runs by itself, and counts rows and hashes.
- **IMPLEMENT**, a school that ended (11a): on the last day the same steps run by themselves.
- **GOTCHA**: `service.db` from last night doesn't know who deleted today. So `deleted` is also written to the far storage at once.
- **GOTCHA**: the AI company, push companies and the school's Canvas hold their own data. The notice says what is theirs.
- **VALIDATE**: a student with data in **every** table of all sections: afterwards the marker text is in no file, table, log or backup that can still be read; a crash after each step; deletion during a sync and during an AI call; a full restore on the next day doesn't bring them back; the ZIP opens on Windows and a phone, and in the PC version; leave code only.

#### 11b, Task 6: Nobody sees another's data (S11-22; "Done when" 2)
- **ACTION**: Extend 01a's two-owner tests to the whole service.
- **IMPLEMENT**, tests that need no upkeep, because they read the list of routes from the app:

| Test | What it does |
|---|---|
| Every route, other's ids | Two students with full data. Ben calls each route with each of Ana's ids: always `not_found`, never `forbidden`, so he doesn't learn that it exists |
| Marker | Every text of Ana holds a marker. Ben opens every page, search, chat and export: never there |
| Same file | Both have the same slides: two files on the disk, and one deletes theirs without harm to the other |
| AI | A stand-in model records all texts: no call holds texts of two students, and no answer is kept for another |
| Jobs | Two students' jobs mixed 1,000 times: each writes only in its own folder |
| Browser | Sign out and in as another on one device, offline copy and messages included |
| Speed | The time for an unknown id and for another's id is the same within the noise |

- **GOTCHA**: a shared cache is the usual way this goes wrong. `architecture.test.ts` fails if a module of `src/server` keeps a `Map` or a variable outside a function, unless the file is on a short list with its reason.
- **VALIDATE**: the tests themselves are tested: take the owner check out of one query, open the wrong folder once, and see them fail.

#### 11b, Task 7: What the operator can see (S11-23)
- **ACTION**: Build `look.ts` and `lock.ts`.
- **IMPLEMENT**: in daily work the operator sees account ids, times, sizes, outcomes. Logs hold the same, for 14 days.
- **IMPLEMENT**, the only way to a student's data: `npm run service -- look --student <id> --reason "..." --request <help id>`. It writes the line to the far storage **first**, and stops if that fails. The reason names no course and no title, since it is kept longer than the data. It then opens a copy that can't change anything, for 60 minutes, and deletes it. The student sees it in Activity at once, with the reason. Without a help request it needs `--emergency`, and Task 9's weekly review names each one.
- **IMPLEMENT**: the far log can be added to, but not changed, with the server's key. The host's own record of logins to the server is switched on and kept for a year.
- **Honest limit**, also in the notice: whoever runs a server can technically read what is on it. These steps make it visible, not impossible. "The operator is a student at your school" is said too, if it is so.
- **IMPLEMENT**, `npm run service -- lock [--student <id>]`: ends sessions, stops syncs, messages and AI, shows "Paused for safety. [Status]". For Task 8.
- **VALIDATE**: look without a reason, with the far storage off (refused), after 60 minutes (gone); a try to change a line of the far log with the server's key fails; the student's Activity.

#### 11b, Task 8: Notice, review, law, and a leak (S11-20, S11-24, S11-25, S11-26)
- **ACTION**: Write the four files in `docs/service/`, and get the outside answers.
- **IMPLEMENT**, `notice.md`, one page, read by two students who then say in their own words what is stored. It holds: who runs it and how to reach them; what is read from Canvas (11a's list) and that nothing is ever changed there; what is stored, where (Q3), for how long; what AI does, where, and what is sent; which companies are involved; what the operator can see; how to take and delete everything, and the 14 days; that course files stay private to each student; that it is a test and Canvas is always right; what happens if it closes. A new version is shown before going on, with what changed.
- **IMPLEMENT**, law (Q11, Q12): the plan gives the qualified person the notice, 11a's list, the list of companies, and the question. **Their written answer is the evidence.** No answer, no pilot. Nothing in this plan says which laws apply.
- **IMPLEMENT**, `review-scope.md`, for the outside reviewer, on a copy of the server with made-up students only:

| In scope | The question |
|---|---|
| Separation: folders, `OwnerDb`, all routes, offline copy, backups | Can student A reach anything of B? The answer in one written sentence is "Done when" 2. |
| Sign-in, sessions, leave code, invites | Take over, reuse, guess, mix up schools |
| Files and links: PDFs, slides, calendar links, `openPublicUrl` | Break out of the reading process, reach inside addresses |
| Course text shown in pages and given to the AI | Run code in the browser, make the AI or chat act |
| Server, keys, updates, backups, operator's way in | Wrong settings, too many rights |
| Not in scope | The school's Canvas, other companies' systems |

- Findings are rated by the reviewer. Critical and high: fixed and **checked again by them** before the first student. Medium: fixed, or a date and reason written down. The report stays private, its result goes into the notice.
- **IMPLEMENT**, `leak-plan.md`, on paper too, since the server may be gone:

| When | What |
|---|---|
| First 15 minutes | `lock`. Don't delete anything. Write down the time and what was seen. |
| First hour | Copy logs and the far log to a safe place. End all sessions. Change, in this order: server login, school's client secret (with the school), AI and push keys, key file, backup key. |
| First day | Who is affected, which data, since when. The school's contact, **within the time from Q4**. Call the qualified person from Q11: who else must be told, and until when. |
| As soon as it is known who | Each student, by the app and the address they gave for help: what happened, which data, what we did, what they can do, whom to ask. No guesses, no "minor". |
| Before going on | Cause fixed, checked by the reviewer or another outsider, a short public note |

- One hour of practice with a made-up case before the pilot ("a student sees another's deadline"). What was missing goes into the plan.
- **VALIDATE**: a checklist with dates in `docs/results/11-gates.md`: notice read by two, opinion received, report received, no critical or high open, practice done.

#### 11b, Task 9: Setup in 5 minutes, then the pilot (S11-30, S11-31; "Done when" 1)
- **ACTION**: Build `StartPage.tsx` and the two-round first sync. Then write `pilot.md` and run it.
- **IMPLEMENT**, first sync in two rounds: round 1 is courses and assignments of **all** current courses, then Today is shown. Round 2 is everything else, course by course. Questions to the student wait until round 2, except the list of courses. Limits for study time start with the defaults of 04a.

| Step | Goal |
|---|---|
| Notice read, [Go on] | 1:15 |
| Log in and agree at Canvas | 1:00 |
| Courses | 0:30 |
| Round 1, for 6 courses | 0:45 |
| Today with real deadlines, leave code saved | 0:30 |
| **Sum** | **4:00**, one minute spare |

- No deadline found: Today says so, with [Add your first deadline] and [Upload a syllabus], which is useful too.
- **VALIDATE**, setup: three people who never saw the app, with a stopwatch, on their own phone or laptop. All under 5 minutes. The fake answers each request in 1 second.

**The pilot.** Four full weeks with normal classes and at least one exam, not starting in the week before one, and ending before finals unless decision 4 is "yes".

| When | What |
|---|---|
| Before | Task 8's checklist is complete. The school knows the dates. A restore was done this week. |
| Day 1 | The first 2 students. Their dates are compared with Canvas by themselves, with a short list. |
| Day 4 | No stop rule hit: the others, up to 10 in all. An invite works once, for 7 days. |
| Each week | Three questions in the app: "Was a date wrong? Did you miss something because of the app? Minutes spent planning?" and [Send my numbers], which shows the numbers first. The user writes down own hours, costs, alerts, each `look`. |
| Day 14 | Go on or stop, against both tables below |
| Day 28 | The end is announced from the start. Each student chooses: stay, if Task 10 says so, or take and delete. |

| Success after four weeks | Target |
|---|---|
| Tokens pasted by anyone | 0. No page has a field for one (11a, Task 3). |
| Students who still open it 5 days a week (PRD part 12) | At least half |
| PRD part 12: wrong dates shown as certain, deadlines missed because of the app | 0 and 0 |
| PRD part 12: planning time, blocks done | Under 10 minutes a week, at least 60 %, for at least half of them |
| Setup under 5 minutes | At least 8 in 10 |
| Data of another student seen | 0 |
| Took and deleted: tried by the ones who leave, and by one volunteer on day 10 | All, without help |
| User's hours and costs | Under the numbers the user wrote before the start |

| Stop rule | What happens |
|---|---|
| Anyone saw another's data, or a break-in is suspected | `lock` at once, then the leak plan |
| The school or Instructure says stop | Syncs stop that hour, then the safe end |
| A deadline missed because of a wrong date shown as certain | No new students, all dates of that kind marked "check in Canvas", until the cause has a test |
| Down for more than 24 hours, or twice more than 4 hours in a week | No new students. A third time: the safe end. |
| The user can't look after it for more than 2 days, and nobody stands in | Status says so, students are told to use Canvas, `lock` if it lasts a week |
| The monthly amount is used up | AI off, the rest goes on |

- **IMPLEMENT**, the safe end, also for closing for good: a date at least 14 days away, unless it is an emergency; a message and a line on Today; no new sign-ins; a reminder 7 days and 1 day before with [Take my data]; on the date syncs, messages and AI stop, and Task 5's deletion runs for everyone; the school is asked to delete our key; server and storage are ended after the 14 days; a last line on the status page. `npm run service -- close --on <date>` does the parts in the app.
- **VALIDATE**: `close` on a copy with 10 made-up students, with the clock moved. A pilot number never contains a title or a grade.

#### 11b, Task 10: Decide (PRD "Order", step 6)
- **ACTION**: The user fills in one page in `docs/results/11-pilot.md`: both tables, hours, costs, the review's open points, what students said.

| Choice | Only if |
|---|---|
| Close | Always allowed. The safe end. The user's own data goes back to the PC (11a, Task 8). |
| Stay at 10 | Targets met, and the user wants to give these hours each semester. The review is repeated after big changes, at least once a year. |
| Grow | Also: a second person on call, costs for the next size from measured numbers, the school's and Instructure's written yes for that size, 11a's signs of a full server looked at. A second school is a new approval with its own Q1 to Q5. |

- **VALIDATE**: the decision and its reason, with a date. No answer within 14 days means "close", so that nobody's data lies around on an unwatched server.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S11-11 AI place, payer, limit | 1 | Ten calls at the edge of a limit |
| S11-12 alerts, status page | 3 | App stopped; 3 of 10 fail |
| S11-13 help | 4 | Request and answer |
| S11-20 notice | 8 | Two readers |
| S11-21 export and delete alone | 5 | Student with data in every table |
| S11-22 separation | 6 (and 11a, 2 and 5) | Seven tests, and tests of the tests |
| S11-23 operator, logged | 7 | Far log, Activity |
| S11-24 laws and school rules | 8 (Q11) | Written opinion |
| S11-25 outside review | 8 | Report, second check |
| S11-26 leak plan | 8 | Practice hour |
| S11-30 under 5 minutes | 9 | Stopwatch, three people |
| S11-31 5 to 10 invited (S) | 9 | One-time invites, at most 10 |
| Order 4, 5, 6 | 8, 9, 10 | Checklist, pilot table, decision |
| Done 1: four weeks, no token | 9 | Success table |
| Done 2: separation confirmed outside | 6, 8 | Reviewer's sentence |
| Done 3: leave and take or delete | 5, 9 | Volunteer on day 10, everyone at the end |
| Part 9: AI model | 1 | Same scoring set, other model |
| S11-01 to S11-04, S11-10 | [11a](#part-11a-approval-official-login-and-the-move-to-a-server) | Trace table there |

Open questions of the PRD: free or paid (11a, decision 2), one school enough (11a, decision 3; Task 10), on call in finals (decision 4).

### Validation Commands
As in 11a, both modes. Also `npm run test:separation` (Task 6), which runs before every new version and stops it if one test fails. No test contacts a real Canvas, AI or push company.

### Acceptance Criteria
- [ ] Every trace row passes, and Task 8's checklist is complete **before** the first outside student
- [ ] A backup was restored on another machine, by following only the written steps
- [ ] The pilot ended with a written decision

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| One person is developer, operator, support and student in finals week | High | High | Decision 4, stop rules, pilot ends before finals |
| Outside answers take months | High | Medium | They are asked in stage 1 and 2. The PC version goes on meanwhile. |
| A wrong date reaches ten people | Medium | High | Day 1 comparison, first 2 students, stop rule |
| A review costs more than the pilot is worth | Medium | Medium | Offer in stage 2, before the server is rented |
| Students feel watched by a fellow student | Medium | Medium | Notice, Activity, no browsing screen |

### Notes
- **Numbers that are choices, not facts**: 60/40, 20 %, 14 days, 60 minutes, all targets of the pilot. They can change after stage 3, but before the first student.
- **Unverified**: push on both phones over days, seconds for a syllabus on a rented server, how to end access at Canvas.
- **Confidence**: 7 out of 10 for the code. The outside answers decide more than the code does.
