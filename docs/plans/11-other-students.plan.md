# Implementation plan: Section 11, Opening it to others

The one plan for this section. It has 2 parts, built in this order. Finish one part, run its checks and commit before starting the next.

| Part | What works after it |
|---|---|
| [11a Approval, official login and a program for others](#part-11a-approval-official-login-and-a-program-for-others) | Only if a school agrees: official login, a signed installer, and updates that arrive by themselves. The user is the only student. |
| [11b Consent, privacy and the pilot](#part-11b-consent-privacy-and-the-pilot) | Only after 11a: 5 to 10 invited students, then a decision |

Inside a part, "this plan" means that part, and "Task 3" means that part's Task 3. A task in another part is written with its label, such as "11a, Task 3".

**Each student installs the app on their own Windows PC** ([SHARED, A11](SHARED.md#a11-section-11-when-everything-is-a-desktop-app)). There is no server, so no student's data ever reaches the user.

| Cut from the earlier plan, which had a rented server | Why |
|---|---|
| Server, proxy, one folder for each student, a database of accounts, moving a student in and out | Every student has a PC and a Windows account of their own |
| Sessions, sign-out on shared browsers, a code for leaving after the school's end | Nobody signs in to the app. It is on their PC, and they can always export and delete. |
| Alerts to the user, a page with the state of the service, far backups, logged looks at student data | There is no service to watch and nothing to look at. A page of known problems stays. |
| AI bill, shared limits, a cloud model | The AI runs on the student's PC or not at all |
| Another sender for messages | ntfy's limit counts for each internet address. Students mostly have their own; a dorm may share one, so 11b, Task 3 measures it. |

## Needs the user

### For part 11a
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | The gates, and the stop after stage 2 | Nothing is built |
| 2 | Free or paid, and who covers the certificate (PRD) | Free for the pilot, paid by you, with a yearly amount you fix in stage 2 |
| 3 | One school or several (PRD) | Built for several, started with one |
| 4 | **If the school's Canvas gives no login without a secret inside the app**: stop, or run a small login service? | Stop. A login service would be a server again, and every student's access would pass through it. |
| 5 | Two keys that must never be lost or leaked: the certificate, and Tauri's update key | Kept by you, in your password manager and on one offline copy. Never in the repo, never given to a chat. |

### For part 11b
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | Who does the outside review (Task 5). Not you, not an AI, not a friend who helped build it. | No review, no pilot |
| 2 | Will you answer within a day, and ship a fix in finals week? (PRD) | "No" means: the pilot ends before finals week |
| 3 | Which address do students write to, and who stands in when you are ill? | An address made for this. Without a second person the stop rule of Task 6 is stricter. |
| 4 | Whom to invite. Friends find it hard to say no. | People who asked, not people you asked twice |

Q2 to Q11 of part 11a must be answered by now. A task that needs one names it.

## Part 11a: Approval, official login and a program for others
### Gate: nothing here is built until all of this is true
| # | Must be true (PRD) | Evidence, in writing | Who |
|---|---|---|---|
| G1 | The MVP met its targets for four straight weeks of a real semester | The table of PRD part 12, filled in for each week, in `docs/results/11-gates.md` | User |
| G2 | A school agrees to official login, with its conditions (0E) | The reply, kept in `CANVAS_PRIVATE_DIR` because it holds names. In the repo only "School A, yes, date". | User asks, school answers |
| G3 | The user still wants to look after a program that other people rely on | Three sentences by the user: who answers in finals week, for how long, and what happens if they stop | User |

One "no" or one missing paper: stop. The user's own app goes on as before, and nothing is lost.

**The stages, and where to stop** (PRD, "Order"):

| Stage | Result | Stop here if |
|---|---|---|
| 1 Approval | G1 to G3, and the school's conditions as a list | The school's conditions can't be met, or **Q1 says: no login without a secret** |
| 2 Costs and duties | Every question below has an answer with its evidence | **They are not acceptable to the user.** No money is spent and no account opened before this point. |
| 3 Login, installer, updates, user alone | This plan, Tasks 2 to 6. Two weeks of real use. | It takes more care than the user wants to give |
| 4 Review | [11b](#part-11b-consent-privacy-and-the-pilot), Tasks 1 to 5 | A serious finding can't be fixed |
| 5 Pilot | 11b, Task 6: 5 to 10 students, four weeks | Any stop rule there |
| 6 Decision | 11b, Task 7: go on, stay small, or close | - |

**This plan will be old when it starts.** Canvas's rules, login and products are changing (PRD part 15). Task 1 checks every line marked "recheck at start" before any code. If reality differs, change this file first.

### Summary
Sorts out the questions only others can answer, and goes through all earlier plans for what assumes that the student is the one who built the app. Then it adds official Canvas login behind the existing boundary, takes the token pages out of what others get, signs the installer, and lets updates arrive by themselves. The inside of the app (facts, planner, messages, study) stays as it is.

### Questions for others
Not guessed here, and no legal conclusions are drawn. Each answer is written into `docs/results/11-gates.md` with its date and evidence.

| # | Question | Who answers | Who asks | Evidence needed | Blocks |
|---|---|---|---|---|---|
| Q1 | **Can a program on a student's own PC log in without a secret inside it** (a "public client" with PKCE, with a return address on `127.0.0.1`)? With any port, or a fixed one? Which kind of key does the school give out, for whom, with which read permissions, until when? | School's Canvas admin, Instructure | User | Written approval | Everything from Task 2 on |
| Q2 | May files and texts by professors be stored on the student's own PC, and read by an AI that runs there? May a professor say no? | School | User | Written conditions | 11b, Task 1 |
| Q3 | Is there an agreement or a security form to sign, although no data leaves the student's PC? Who can sign it? | School | User | The papers | Stage 4 |
| Q4 | How does the school end it, and whom do we tell about a hole or a leak, within what time? | School | User | Written conditions, a contact | Task 3; 11b, Task 5 |
| Q5 | Does the school want AI study tools off for some courses (10c)? | School | User | Written conditions | 11b, Task 1 |
| Q6 | Does the API policy ask for a partnership subscription, also for a small pilot and a free app? Terms and cost? (S11-04) | Instructure | User | Signed or written terms | Stage 2 |
| Q7 | Is an hourly read from many PCs allowed? How are limits counted: for each student, key or school? | Instructure, school | User | Written answer | Task 3 |
| Q8 | How must AI use be disclosed, if the AI runs on the student's PC? | Instructure, school | User | Written answer | 11b, Task 1 |
| Q9 | Which login is right at that time: "Log in with Canvas" or the planned user API keys? | Instructure | User | Current official docs | Task 2 |
| Q10 | May students go on with calendar links and uploads after a school ended its approval? | School, Instructure | User | Written answer | Task 3. **Off until answered.** |
| Q11 | Which student-privacy laws and school rules apply to a program that stores everything on the student's own PC, what is our role, and which duties follow (notice, age, leaks)? What must the terms of use say, and should a company or insurance stand between the user and a claim? (S11-24) | Someone qualified in this field | User | A written opinion | Stage 4 |
| Q12 | What does everything cost? | Each provider | User | Written offers | Stage 2 |

**Costs without guessed prices.** One row each for: certificate, Instructure, security review, qualified advice, place for the installer and the update file, the user's own hours. Each has: price from an offer, unit (year, once), and who pays. Nothing here grows with the number of students except the user's hours.

### User Story
As a student at an approved school, I want to install one program, log in the way I always do, and find my deadlines, without a token and without anyone else seeing them.

### Problem -> Solution
The app belongs to the one who built it, with a token that Canvas forbids others to share -> the same app with official login, a signature, and updates that nobody has to think about.

### Metadata
- **Complexity**: XL in responsibility, Small in code (about 12 small files)
- **Source PRD**: [docs/prd/11-other-students.md](../prd/11-other-students.md): S11-01 to S11-04, S11-10, and "Order", steps 1 to 3
- **Needs first**: Sections 0 to 8. Sections 9 and 10 are included if they are built.
- **Proves again**: PRD part 9 "Canvas access", now for real

### What Section 0 decides
| Result | What changes here |
|---|---|
| 0E: official login refused | Section 11 is dropped, or tried at another school |
| 0E: possible | Its conditions answer Q1 to Q5 in part |

### Readiness audit
Every earlier plan was read for one assumption: the student built the app and can repair it.

| Plan | What it assumes | Change needed |
|---|---|---|
| 01a | Installer built and run on the same PC, not signed; updates by hand | Task 5 |
| 01a | If the app can't start, its window shows a reason that the builder understands | Words for others, and where to get help: 11b, Task 3 |
| 01a | Phone access means installing Tailscale and typing one command | Stays, as something extra. The app is complete without the phone. |
| 01a, 05a | Data folder, secrets and `ntfy` topic belong to one Windows account | Nothing. Two students on one PC have two Windows accounts, and Windows keeps them apart. |
| 01b | Token pages, any Canvas address | Not in the program that others get. Only approved schools' addresses: Task 4. |
| 01b | After waking, one sync at once | Fine for one PC. Many PCs at the full hour: a minute of its own for each, Task 3. |
| 02a | The student chose, installed and scored the model with `npm run score` | A short list of models that the user scored: 11b, Task 1 |
| 02c, 08a | The first sync and the first syllabi may take a while | Two rounds, so Today is there after a minute: 11b, Task 4 |
| 10c | Each student judges 50 questions before help opens | Judged once by the user for a listed model: 11b, Task 1 |
| 02b to 10b, except above | Nothing. Everything is on the student's own PC. | - |

**The five roads of PRD part 9**: Canvas access: open, one new file behind `CanvasLogin`. Data without the API: open in the code, whether others may use it is Q10. Where it runs: each student's PC. AI model: open. Number of users: one for each installed app; the owner column stays as it is.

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
What is on the screens and in which order. How it looks comes from the approved `DESIGN.md`.
```
BEFORE                                 AFTER
 Connect Canvas                         Your school   [ School A      v ]
 1 address [ school.instructure.com ]   [Log in with Canvas]   opens your normal browser
 2 token   [ ************* ]            We read your courses, files, deadlines and
 3 expires [ 2027-01-25 ]               your own grades. We never change anything.
 [Check]                                What is stored, where, how long: [Read this]
                                        "Waiting for Canvas in your browser..."  [Cancel]
SETTINGS
 School A, connected. Last sync 12 min ago
 Version 1.4.0, up to date. Looked 2 hours ago
```
| Touchpoint | Behavior |
|---|---|
| The school ended it | "Your school no longer allows this app to read Canvas, since Oct 5. Nothing new arrives. Your data is on this PC. [Take my data] [Delete everything]" |
| Canvas ended this login | "Canvas needs you to log in again. [Log in with Canvas]". On the phone: "Log in again in the app on your PC." All data stays. |
| An update is ready | It is installed when the window is closed and nothing runs. Afterwards one line: "Updated to 1.4.1. What changed: ..." |
| No contact for 14 days | "This version may be old. The app couldn't look for updates since Oct 5." |

### Mandatory Reading
[Part 01a](01-canvas-connection.plan.md#part-01a-foundation), all. [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection): CANVAS_BOUNDARY, Tasks 2, 3, 5, 7, 8, 10. [SHARED](SHARED.md#architecture): A5, A10, A11. [Section 0 plan](00-prove-the-risks.plan.md), endpoints and Task 1. [PRD](../PRD.md) parts 9, 11, 12, 15.

### External Documentation
Canvas facts come only from PRD part 15 and the Section 0 plan: several users need official login, nobody may be asked to paste a token, access lasts one hour and can be renewed, API use needs Instructure's authorization, AI use must be disclosed. **Everything else about Canvas in this plan is "recheck at start"**, and was not looked up.

Checked 27 December 2026:

| Topic | Source | Key takeaway |
|---|---|---|
| Login from a desktop program | [RFC 8252](https://www.rfc-editor.org/rfc/rfc8252) | Use the student's normal browser, never a window inside the app, which could copy the password. Return address on `127.0.0.1`; the login server "MUST allow any port". Open the port only for the login. A secret shipped to many people is no secret. |
| Login safety | [RFC 9700](https://www.rfc-editor.org/rfc/rfc9700.html) | One-time `state`. PKCE for programs without a secret. An app that talks to **several** login servers must defend against mix-ups: compare the issuer, or use a return address of its own for each. |
| Updates | [Tauri updater](https://v2.tauri.app/plugin/updater/) | Needs a signature, which "cannot be disabled". A static JSON file is enough, for example at GitHub Releases. On Windows the app ends by itself while an update is installed. |
| Signature and warnings | [Tauri](https://v2.tauri.app/distribute/sign/windows/) | Also with a certificate, SmartScreen may warn "until the file and the certificate build enough reputation". An expensive (EV) one no longer changes that. |

New library: `tauri-plugin-updater` (official).

### Patterns to Mirror
From the earlier plans, planned and not yet real code: all of 01a, CANVAS_BOUNDARY (01b). This plan adds one, also **planned, not yet real code**.

#### OFFICIAL_LOGIN
```rust
// crates/engine/src/canvas/official_login.rs - the second CanvasLogin of 01b. sync.rs, client.rs and everything above don't change.
pub fn official_login(engine: &Engine, owner: &Id, school: &SchoolLogin) -> impl CanvasLogin;   // kind: OfficialLogin
pub struct SchoolLogin { pub id: String, pub label: String, pub origin: String, pub client_id: String,   // no secret in here
    pub permissions: Vec<String>, pub status: SchoolStatus }                                             // Approved | Ended
// The renewal value is kept with save_secret (01a). Access itself lives only in memory.
```

### Files to Change
| File | Action | Justification |
|---|---|---|
| `docs/results/11-gates.md` | CREATE | Gates, answers, costs. Aliases only. |
| `crates/engine/src/canvas/`: `official_login.rs`, `sign_in.rs`, `permissions.rs`, `schools.rs`, `schools.json`; `connect.rs`, `address.rs`, `sync.rs`, `token_login.rs` | CREATE; UPDATE | Real login; approved schools only; tokens only with a build switch |
| `crates/rules/src/canvas/connection_state.rs`, `sync_timing.rs` | UPDATE | Two new cases; a minute of its own |
| `src-tauri/src/updates.rs`, `src-tauri/tauri.conf.json`, `crates/engine/src/core/platform.rs` | CREATE; UPDATE | Looking for updates and installing them; signing |
| `scripts/release.mjs`; `package.json`, `src-tauri/Cargo.toml`, `src-tauri/src/main.rs` | CREATE; UPDATE | `npm run release`, the steps of Task 5, for the user; the updater plugin |
| `src/web/canvas/LogInPage.tsx`, `src/web/settings/` | CREATE; UPDATE | Screens |
| `tests/support/fake_canvas/` | UPDATE | Login pages in the fake |

### NOT Building
- Anything in 11b: consent for the AI, help, the review, the pilot.
- Passwords, accounts of our own, a server of any kind, a list of who installed the app.
- A screen for schools or professors, payments, an app store version, macOS.
- Sharing anything between students.

### Step-by-Step Tasks

#### 11a, Task 1: Recheck and decide (S11-04, stages 1 and 2)
- **ACTION**: Fill `docs/results/11-gates.md`: gates, Q1 to Q12, costs, and this list. No code.
- **IMPLEMENT**, recheck at start, read by the user in a browser: tokens and their planned replacement; the policy's text, also about AI; how login, renewal and **ending** an access work for a program without a secret; names of read permissions, and whether extra parts of an answer (`include[]`) need their own; whether a renewal value changes with each use and how long it lasts; support for PKCE, issuer and a return address on `127.0.0.1`; whether `/users/self` gives the same id with a token and with official login; the ten addresses above.
- **GOTCHA**: the policy's section 3(j) also covers Canvas's documentation (Section 0 plan). An AI assistant doesn't fetch it, unless the written terms allow that.
- **VALIDATE**: every row has a date and evidence, or the word "open". An open row that blocks a task stops that task. **Q1 first**: a "no" there ends the section before anything is paid. The user writes "go on" or "stop" under stage 2.

#### 11a, Task 2: Log in with Canvas (S11-01, S11-03)
- **ACTION**: Build `permissions.rs`, `schools.rs`, `sign_in.rs`, `official_login.rs`. Move what is general from `simulated_official_login.rs`.
- **MIRROR**: OFFICIAL_LOGIN, CANVAS_BOUNDARY
- **IMPLEMENT**, the trip:
```
POST /api/canvas/sign-in { school_id }    pc_only. The school must be approved. New state and PKCE verifier (32 random bytes each), 10 minutes.
                                          Opens one port on 127.0.0.1, only for this. Opens the school's Canvas in the student's normal browser.
at Canvas                                 the student logs in there and agrees. We never see a password.
http://127.0.0.1:<port>/<school id>/done?code&state
                                          the state fits, is new and unused, and the path is this school's. Then the port closes.
                                          The browser shows one sentence: "Done. Go back to the app." No script, no data.
app to Canvas                             code + verifier -> access and renewal value
  who?                                    /users/self -> first time: this is the student. Later: the same person, or nothing changes (01b, Task 5).
```
- **IMPLEMENT**: this small listener is not the phone listener and shares no route with it. It answers one request, and closes after 10 minutes or on [Cancel]. Each school has its own path, which is the defense against mix-ups. If Q1 asks for a fixed port, a port in use gives a sentence with what to do.
- **IMPLEMENT**, least access: `permissions.rs` maps each address in `endpoints.rs` to one permission. A test fails if one side has an entry the other lacks. A new endpoint in a later section therefore needs a new "yes" by the school.
- **IMPLEMENT**, several schools: `schools.json` is part of the program: label, address, client id, permissions, status. A new school, or the end of one, is a new version of the app (Task 5).
- **GOTCHA**: code, state and answers of the login never reach a log. Another program on the PC can also listen on `127.0.0.1` or see the address; PKCE makes a stolen code useless.
- **VALIDATE**: the fake Canvas gets a login page and an exchange. A state used twice, too old, for another school; a code used twice; [Cancel] at Canvas and in the app; a second login while the first waits; a request to the port from another page; `describe_for_each_login!` with the real implementation in place of the simulated one.

#### 11a, Task 3: Renewing, and when it ends (S11-02)
- **ACTION**: Finish `official_login.rs`; extend `connection_state.rs` and `sync_timing.rs`.
- **MIRROR**: `CanvasLogin` (`get_access`, `renew_after_refusal`)
- **IMPLEMENT**: `get_access` renews when under 5 minutes are left, one renewal at a time, because the renewal value may change with each use. The new value is saved before the access is used.

| What Canvas answers to a renewal | State | What the student reads |
|---|---|---|
| Works | working | - |
| Not reachable, 5xx | offline | Next round. Never "removed". |
| This student's renewal is refused | expired | "Canvas needs you to log in again" |
| The app itself is refused (client unknown or switched off) | blocked | "Your school's Canvas doesn't accept this app at the moment. [Known problems]" |
| `schools.json` of a newer version says `Ended` | blocked | The sentence for "The school ended it" |

- **IMPLEMENT**: the message for `expired` (05a, Task 5) then says "Log in to Canvas again in the app on your PC." The messages about a token's end date never apply here.
- **IMPLEMENT**, when a school has ended: no more calls to it. Everything stays readable, with [Take my data] and [Delete everything] (01a). Calendar link and uploads are offered only if Q10 says yes.
- **IMPLEMENT**, timing: `sync_timing.rs` adds a fixed number of minutes from 0 to 59, made once by chance for each installation, so that many PCs don't ask at the same moment. Q7 may ask for a longer pause than an hour; then `sync_minutes` can't go below it.
- **GOTCHA**: a school's own maintenance can look like the end. That is why only a new version says "ended".
- **VALIDATE**: each row with the fake; two calls that need a renewal at the same moment (one renewal); a crash between renewal and save (log in again, no data lost); a school that comes back continues without duplicates.

#### 11a, Task 4: What others get (S11-01, "Done when" 1)
- **ACTION**: Split off the token login.
- **IMPLEMENT**: the Cargo feature `token-login` holds `token_login.rs`, its routes and pages. It is on in development builds and off in released ones. So a student's program has no field and no route that takes a token. `normalize_address` accepts only the addresses in `schools.json` there.
- **IMPLEMENT**, the user goes first: [Log in with Canvas] in an app that has a token connection swaps the login and keeps everything else. The school's address and the person must be the same (01b, Task 5). Then the token is deleted from Windows' store, and the app links to Canvas to delete it there too.
- **GOTCHA**: if the recheck shows that the person id differs between token and official login, the user confirms the swap by hand, with an activity entry.
- **VALIDATE**: a test sends a token to every route of a released build and finds it nowhere; the swap with made-up data adds nothing twice; a swap by another person changes nothing.

#### 11a, Task 5: Signed installer and updates (S11-10)
- **ACTION**: Set up signing, build `updates.rs` and `release.mjs`, and write the steps for the user.
- **IMPLEMENT**, two signatures that do different things: the **certificate** tells Windows who made the program, and **Tauri's update key** tells the app that an update is ours. Both keys come from the user's environment when they run `npm run release`, never from a file in the repo, and never in a chat.
- **IMPLEMENT**, a release, run by the user: all checks, version number, `tauri build`, signatures, a list of changes in plain words, upload of the installer and `latest.json` to a GitHub Release. **The user runs the new version on their own PC for two days first**, and only then uploads `latest.json`. A fix for a hole may skip the two days.
- **IMPLEMENT**, in the app: a job looks once a day for a newer version. It is downloaded, its signature checked, and it is installed when the window has been closed for 10 minutes, no job runs and no study block is started. The app comes back hidden. A backup is made before (01a, MIGRATION_PATTERN). There is no switch against updates, and the notice (11b) says so.
- **IMPLEMENT**: a bad version is repaired by a newer one, never by going back, because the database may have changed.
- **GOTCHA**: a lost update key means that no installed app can ever be updated again. A leaked one means that somebody else can send programs to every student. That is why decision 5 stands at the top.
- **GOTCHA**: 01a's rule for start with Windows (written again at every start) also covers updates.
- **VALIDATE**: against a small local file server in tests: newer, same and older version, wrong signature, half a file, no internet, an update during a running job (waits), the 14-day line. By the user: a real update from one released version to the next, on their own PC and on one PC that never had the app.

#### 11a, Task 6: Two weeks alone
- **ACTION**: The user lives with the released version, official login and automatic updates.
- **VALIDATE**: each PRD part 12 measure at least as good as before, one real update arrived by itself, every hour spent is written down. Then the user decides about stage 4.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S11-01 official login, only the read access used | 2, 4 | `permissions.rs` equals `endpoints.rs`, sign-in stories |
| S11-02 renew, explain when the school removes it | 3 | Renewal table |
| S11-03 more than one school | 2 | Two schools in the fake |
| S11-04 what Instructure requires | 1 | Q6 to Q9 with evidence |
| S11-10 signed installer, updates by themselves | 5 | Update tests, real update by the user |
| Order 1, 2 approval, costs, stop | 1 | `11-gates.md` |
| Order 3 installer, updates and login, user the only student | 2 to 6 | Two weeks |
| Part 9: Canvas access | 2 | `describe_for_each_login!` with the real login |
| S11-11 to S11-13, S11-20 to S11-31, "Done when" | [11b](#part-11b-consent-privacy-and-the-pilot) | Trace table there |

Section 11 has no L items.

### Validation Commands
As in [part 01a](01-canvas-connection.plan.md#part-01a-foundation): `npm run check`, `npm test`, `npm run build`, `npm run test:e2e`, `npm run test:window`, `npm run audit`. Tests run with and without the feature `token-login`. No test contacts a real Canvas or GitHub.

`architecture.rs` also fails if a file outside `crates/engine/src/canvas` names `token-login`, or if anything that looks like a private key or a client secret is in the repo.

### Acceptance Criteria
- [ ] Every gate and question has written evidence, and the user wrote "go on" after stage 2
- [ ] Every trace row passes, with and without `token-login`
- [ ] Two weeks of use by the user alone are written down

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Canvas gives no login to a program without a secret | **High** | High | Q1 is asked first, before any cost. Decision 4. |
| Canvas's login or rules changed | High | High | Task 1. One file knows the login. |
| The school's approval is withdrawn | Medium | High | Words, data stays with the student, export |
| A bad update reaches everyone | Medium | High | Two days on the user's PC, backup before each update, fix by a newer version |
| Update key lost or leaked | Low | High | Decision 5 |

### Notes
- **Unverified**: how Windows treats the first downloads of a newly signed installer. The pilot's page shows the students what they may see.
- **Confidence**: 7 out of 10 for updates and installer. 4 out of 10 that the login works like this, since it depends on Q1.

## Part 11b: Consent, privacy and the pilot
**Starts only after stage 3 of [part 11a](#part-11a-approval-official-login-and-a-program-for-others)**: the gates hold, the user has lived with the released version for two weeks, and has written "go on". The same warning holds: this plan will be old when it starts. Its lines marked "recheck at start" come first.

### Summary
Makes the app fit for people who didn't build it: a clear yes for the AI, rules of the school, help with a report they can read before sending, a setup of five minutes, a notice in plain words, an outside security review, a plan for a hole, and a pilot with 5 to 10 invited students. It ends with a decision, and "close it" is one of the good answers.

### User Story
As an invited student, I want help with my semester from an app that says what it stores, works when I need it, and lets me leave with everything.

### Problem -> Solution
An app that works for its builder -> an app with words, limits and exits, and a second pair of eyes before anyone else relies on it.

### Metadata
- **Complexity**: Medium in code. More than half of the work is not code.
- **Source PRD**: [docs/prd/11-other-students.md](../prd/11-other-students.md): S11-11 to S11-13, S11-20 to S11-26, S11-30, S11-31, and "Order", steps 4 to 6
- **Needs first**: 11a complete

### UX Design
```
A new student, under 5 minutes after the installer
 1 What is stored, where, how long, who made it, what AI does      [Go on]
 2 Your school [School A]   [Log in with Canvas]   (at Canvas: [Authorize])
 3 Your courses  [x] Bio  [x] Stats  [ ] Old club   [OK]
 4 TODAY. 14 deadlines found in 2 courses. Next: Stats HW 3, Thu 11:59 pm
   Still reading 2 syllabi. It gets better by itself.
   Later: [Messages on my phone] [AI: off, read more] [Backups]
```
| Touchpoint | Behavior |
|---|---|
| AI is off, or the PC is too small for it | "AI reading is off. Everything else works." Fields that the AI would fill can be typed, as in 02c. |
| Something keeps failing | The status line names it in words, with [What can I do?] and [Make a report] |
| [Make a report] | The whole text of the report, word by word, before anything leaves. [Copy] [Not now]. The student sends it by email themselves. |
| Every date | One line in the notice and in Help: "Canvas is always right. Look there before a deadline that matters." |

### Mandatory Reading
[Part 11a](#part-11a-approval-official-login-and-a-program-for-others), all. [Part 01a](01-canvas-connection.plan.md#part-01a-foundation): Tasks 9 and 10. [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents): AI_BOUNDARY, Tasks 5, 6, 8. [Part 10c](10-study-mode.plan.md#part-10c-study-help-from-the-ai): Tasks 1 and 5. [PRD](../PRD.md) parts 8, 11, 12.

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/src/ai/ai_queue.rs`, `ai_model.rs`; `crates/engine/src/ai/may_use_ai.rs`, `known_models.json` | UPDATE; CREATE | Consent, school's rules, `AiStatus::SwitchedOff`, models the user scored |
| `crates/engine/src/study/may_help.rs`, `quality_gate.rs`; `crates/engine/src/canvas/schools.json` | UPDATE | The school's rules; judged once |
| `crates/engine/src/canvas/sync.rs` | UPDATE | First sync in two rounds |
| `crates/engine/src/core/report.rs` | CREATE | What a report holds |
| `src/web/start/`: `NoticePage.tsx`, `StartPage.tsx`; `src/web/settings/`: `HelpPage.tsx`, `AiConsent.tsx` | CREATE | Screens |
| `docs/service/`: `notice.md`, `known-problems.md`, `leak-plan.md`, `review-scope.md`, `pilot.md` | CREATE | Read by people. The app shows `notice.md`. |

### NOT Building
- Any way for the user to reach a student's PC or data. No numbers are sent by themselves, not even a count of installations.
- Payments, advertising, statistics tools, any use of student data to train a model.
- A help desk, live chat, phone support.

### Step-by-Step Tasks

#### 11b, Task 1: The AI: consent, rules, models (S11-11; Q2, Q5, Q8)
- **ACTION**: Build `may_use_ai.rs` and `AiConsent.tsx`.
- **IMPLEMENT**: `may_use_ai(db)` answers yes only if the student turned the AI on and the school allows it (`SchoolRules` in `schools.json`: AI off, or AI study tools off for the school or a course). `ai_for(db)` asks it before each call. Not yes: the job answers `Waiting(AiStatus::SwitchedOff)`, as when Ollama is off today. Taking it back works at once and drops the running call.
- **IMPLEMENT**, the consent page: the AI runs on this PC and nothing leaves it; what it reads (syllabi, announcements, slides, chat); that it makes mistakes and shows its source; what it needs. Off until the student says yes.
- **IMPLEMENT**, what the PC needs: `known_models.json` names the models that passed `npm run score` on the user's PC, with exact version, download size and memory. The page compares them with the PC and says "This PC is too small for it" before anything is downloaded. Ollama itself is installed by the student from its own site.
- **IMPLEMENT**, 10c: `is_gate_open` is open for a model and instruction version that the user judged with their own courses, also listed there. `may_help` gets a first row for the school's rule. The student sees "Your school switched this off", and can't switch it on.
- **VALIDATE**: every page of 02 to 10 with the AI switched off; consent taken back in the middle; a school rule for one course; an unlisted model (works, but study help stays closed until judged).

#### 11b, Task 2: Nobody sees another's data (S11-22; "Done when" 2)
- **ACTION**: Write down why it holds, and test the few places where something leaves the PC.
- **IMPLEMENT**: the complete list of addresses the app may call, in `architecture.rs`: the school's Canvas, links that the student gave (02b), ntfy, Ollama on this PC, the update file. A test runs the whole-app stories and fails on any other.
- **IMPLEMENT**: the two-owner tests of 01a and 01b stay as they are. They also protect two connections in one database, should that ever come.
- **VALIDATE**: a marker in every text of the made-up courses is in no call except the ones that must hold it (a message at ntfy, the AI on this PC); a report (Task 3) holds none; a second Windows account can't open the data folder (by the user, once).

#### 11b, Task 3: Help and reports (S11-12, S11-13, S11-23)
- **ACTION**: Build `report.rs`, `HelpPage.tsx` and `known-problems.md`.
- **IMPLEMENT**: [Help] answers the ten things most likely to go wrong. Then [Known problems], a public page in the project's repo that the user keeps, opened in the student's browser, and [Make a report].
- **IMPLEMENT**, a report is a closed list, built by one function: app and Windows version, state of the connection, last outcome of each kind of sync with its error code, job errors by code, free space, AI status. **No titles, names, addresses, dates, texts or log lines.** The student sees all of it, may add words, copies it, and sends it themselves to the address of decision 3.
- **IMPLEMENT**: a failed sync is told to the student by 05a's rules after 24 hours, with what they can do. The user learns of it only from a report.
- **IMPLEMENT**: the page says that nobody will ever ask for a password, code or token.
- **IMPLEMENT**, ntfy: how many calls to ntfy the app made today stands in the report. If students behind one address of a dorm hit ntfy's daily limit (05a), the app says so, and messages go on the next day. Whether that happens is seen in the pilot.
- **GOTCHA**: a wrong date reported here goes first. It becomes a test, a fix, and a line under known problems.
- **VALIDATE**: a report from an app full of marker words holds none of them; every error code has a sentence in Help.

#### 11b, Task 4: Setup in 5 minutes (S11-30)
- **ACTION**: Build `StartPage.tsx` and the first sync in two rounds.
- **IMPLEMENT**: round 1 is courses and assignments of **all** current courses, then Today is shown. Round 2 is everything else, course by course. Questions to the student wait until round 2, except the list of courses. Limits for study time start with the defaults of 04a.

| Step, after the installer | Goal |
|---|---|
| Notice read, [Go on] | 1:15 |
| Log in and agree at Canvas | 1:15 |
| Courses | 0:30 |
| Round 1, for 6 courses | 0:45 |
| Today with real deadlines | 0:15 |
| **Sum** | **4:00**, one minute spare |

- No deadline found: Today says so, with [Add your first deadline] and [Upload a syllabus], which is useful too.
- **VALIDATE**: three people who never saw the app, with a stopwatch, on their own PC. All under 5 minutes. The time for the installer and its warnings is written down apart. The fake answers each request in 1 second.

#### 11b, Task 5: Notice, law, review, and a plan for a hole (S11-20, S11-21, S11-24 to S11-26)
- **ACTION**: Write the files in `docs/service/`, and get the outside answers.
- **IMPLEMENT**, `notice.md`, one page, read by two students who then say in their own words what is stored. It holds: who made it and how to reach them; what is read from Canvas (11a's list) and that nothing is ever changed there; that everything is stored on this PC, in which folder, until the student deletes it; what AI does, on this PC; which companies see something (ntfy sees message texts, GitHub sees that a PC looks for updates, Tailscale if the phone is set up, the school's Canvas); that the maker can't see any data; how to take and delete everything (01a, Task 10), and that a second backup folder is the student's own to clear; that updates install themselves; that it is a test and Canvas is always right; what happens if it ends. A new version is shown before going on, with what changed.
- **IMPLEMENT**, law (Q11): the user gives the qualified person the notice, 11a's list, the list of companies, and the question. **Their written answer is the evidence.** No answer, no pilot. Nothing in this plan says which laws apply.
- **IMPLEMENT**, `review-scope.md`, for the outside reviewer, with the source, the installer and made-up data only:

| In scope | The question |
|---|---|
| Everything that leaves the PC; reports; logs; backups | Can data of one student reach another student, or the maker? The answer in one written sentence is "Done when" 2. |
| Login: port on `127.0.0.1`, state, PKCE, several schools, stored renewal value | Take over, reuse, guess, mix up schools |
| Updates: key, file, signature, how a release is made | Send a foreign program to the students |
| Files and links: PDFs, slides, calendar links, `open_public_url` | Break out of the reading child, reach inside addresses |
| Course text shown in the window and given to the AI | Run code in the web view, reach the command `api`, make the AI or Chat act |
| Phone listener and its guard | Get in from the wifi, from a web page, from a shared Tailscale device |
| Not in scope | The school's Canvas, other companies' systems, a PC that is already taken over |

- Findings are rated by the reviewer. Critical and high: fixed and **checked again by them** before the first student. Medium: fixed, or a date and reason written down. The result goes into the notice.
- **IMPLEMENT**, `leak-plan.md`, on paper too:

| When | What |
|---|---|
| First hour | Write down the time and what was seen. Can it still be used? If yes: a line under known problems with what to do now, such as "Quit the app" or "Turn phone access off". |
| If the update key or certificate may have leaked | Take `latest.json` away. Tell every student by email not to update. Have the certificate revoked. |
| If the login is affected | The school switches off our key. The renewal values end with it. |
| First day | The school's contact, **within the time from Q4**. Call the qualified person from Q11: who must be told, and until when. |
| Fix | A new version without the two days of waiting. Apps that are on get it within a day. |
| As soon as it is known who | Each pilot student, by the email address they gave: what happened, which data, what they can do, whom to ask. No guesses, no "minor". |
| Afterwards | A test for the cause, checked by the reviewer or another outsider, a short public note |

- One hour of practice with a made-up case before the pilot ("a report held a course name"). What was missing goes into the plan.
- **GOTCHA**: a PC that stays off doesn't get the fix. That is why the user keeps the email address of each pilot student, outside the repo, and deletes the list when the pilot ends.
- **VALIDATE**: a checklist with dates in `docs/results/11-gates.md`: notice read by two, opinion received, report received, no critical or high open, practice done.

#### 11b, Task 6: The pilot (S11-31; "Done when" 1 and 3)
- **ACTION**: Write `pilot.md` and run it. Four full weeks with normal classes and at least one exam, not starting in the week before one, and ending before finals unless decision 2 is "yes".

| When | What |
|---|---|
| Before | Task 5's checklist is complete. The school knows the dates. |
| Day 1 | The first 2 students. They compare their dates with Canvas themselves, with a short list. |
| Day 4 | No stop rule hit: the others, up to 10 in all. The school's key works only for invited students, if it can do that (Q1). |
| Each week | Three questions by email: "Was a date wrong? Did you miss something because of the app? Minutes spent planning?" and [My numbers] in the app, which the student sees and copies. The user writes down own hours, costs and reports. |
| Day 10 | One volunteer takes everything and deletes everything |
| Day 14 | Go on or stop, against both tables below |
| Day 28 | The end is announced from the start. Each student chooses: stay, if Task 7 says so, or take and delete. |

| Success after four weeks | Target |
|---|---|
| Tokens pasted by anyone | 0. The program has no field for one (11a, Task 4). |
| Students who still open it 5 days a week (PRD part 12) | At least half |
| PRD part 12: wrong dates shown as certain, deadlines missed because of the app | 0 and 0 |
| PRD part 12: planning time, blocks done | Under 10 minutes a week, at least 60 %, for at least half of them |
| Setup under 5 minutes | At least 8 in 10 |
| Data of another student seen | 0 |
| Took and deleted, by the volunteer and by the ones who leave | All, without help |
| User's hours and costs | Under the numbers the user wrote before the start |

| Stop rule | What happens |
|---|---|
| Anyone's data reached somebody else, or a break-in is suspected | The leak plan |
| The school or Instructure says stop | A version with the school as `Ended`, that day, and an email to all |
| A deadline missed because of a wrong date shown as certain | No new students, all dates of that kind marked "check in Canvas", until the cause has a test |
| A version that doesn't start, or loses data, for more than one student | No new students and no other change until it is repaired. A second time: the safe end. |
| The user can't look after it for more than 2 days, and nobody stands in | Known problems says so, and students are told to use Canvas |

- **IMPLEMENT**, the safe end, also for closing for good: a date at least 14 days away, unless it is an emergency; an email and a last version that says so on Today, with [Take my data] and [Delete everything]; on the date the school switches off our key. The app then still opens with the old data, and can be uninstalled. `latest.json` stays for a year, so that a hole found later can still be closed.
- **VALIDATE**: the last version against made-up data, with the clock moved. A pilot number never contains a title or a grade.

#### 11b, Task 7: Decide (PRD "Order", step 6)
- **ACTION**: The user fills in one page in `docs/results/11-pilot.md`: both tables, hours, costs, the review's open points, what students said.

| Choice | Only if |
|---|---|
| Close | Always allowed. The safe end. The user's own app goes on as long as the school allows it. |
| Stay at 10 | Targets met, and the user wants to give these hours each semester. The review is repeated after big changes, at least once a year. |
| Grow | Also: a second person who can ship a fix, and the school's and Instructure's written yes for that size. A second school is a new approval with its own Q1 to Q5. |

- **VALIDATE**: the decision and its reason, with a date. No answer within 14 days means "close", so that nobody relies on a program that no one repairs.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S11-11 AI on the student's PC or not at all | 1 | All pages with the AI switched off |
| S11-12 own failures seen, report by hand, known problems | 3 | Report test, every code has a sentence |
| S11-13 help | 3 | Help page, address of decision 3 |
| S11-20 notice | 5 | Two readers |
| S11-21 export and delete alone | 5 (built in 01a, Task 10), 6 | 01a's tests, volunteer on day 10 |
| S11-22 separation | 2 | Closed list of addresses, marker test |
| S11-23 user can't read student data | 3 | Marker test on reports |
| S11-24 laws and school rules | 5 (Q11) | Written opinion |
| S11-25 outside review | 5 | Report, second check |
| S11-26 plan for a hole | 5 | Practice hour |
| S11-30 under 5 minutes | 4 | Stopwatch, three people |
| S11-31 5 to 10 invited (S) | 6 | At most 10 |
| Order 4, 5, 6 | 5, 6, 7 | Checklist, pilot table, decision |
| Done 1: four weeks, no token | 6 | Success table |
| Done 2: separation confirmed outside | 2, 5 | Reviewer's sentence |
| Done 3: leave and take or delete | 6 | Volunteer on day 10, everyone at the end |
| S11-01 to S11-04, S11-10 | [11a](#part-11a-approval-official-login-and-a-program-for-others) | Trace table there |

Open questions of the PRD: login without a secret (11a, Q1 and decision 4), free or paid (11a, decision 2), one school enough (11a, decision 3; Task 7), finals (decision 2).

### Validation Commands
As in 11a. No test contacts a real Canvas, ntfy or GitHub.

### Acceptance Criteria
- [ ] Every trace row passes, and Task 5's checklist is complete **before** the first outside student
- [ ] The pilot ended with a written decision

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| One person is developer, support and student in finals week | High | High | Decision 2, stop rules, pilot ends before finals |
| Outside answers take months | High | Medium | They are asked in stages 1 and 2. The user's own app goes on meanwhile. |
| A wrong date reaches ten people | Medium | High | Day 1 comparison, first 2 students, stop rule |
| Students' PCs differ from the user's: small, old, off all day | High | Medium | AI is optional, the phone keeps its copy, three different PCs in Task 4 before the pilot |
| A review costs more than the pilot is worth | Medium | Medium | Offer in stage 2 |

### Notes
- **Numbers that are choices, not facts**: 14 days, all targets of the pilot. They can change after stage 3, but before the first student.
- **Confidence**: 7 out of 10 for the code. The outside answers decide more than the code does.
