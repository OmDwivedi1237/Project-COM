# The implementation plans

This folder says how to build the study assistant, step by step: one implementation plan for each PRD section. They are ready to build from, so no further plan is needed on top. The [build log](../BUILD-LOG.md) says what is built. **The app is one Tauri desktop app for Windows with everything inside it.** **How it looks is being redone**: no screen is built until [DESIGN.md](../../DESIGN.md) is replaced and approved. **What** the app should do is in the [main PRD](../PRD.md) and `docs/prd/`. **How** to build it is here. [SHARED.md](SHARED.md) holds the rules, the shared names, the decisions and every mistake found so far.

## Build order

Go from top to bottom. Each row only needs the ones above it. A large section has parts (01a, 01b) inside its one plan file, and the links jump to them. The app is worth using every day after 05b. The full first version (the MVP) is Sections 0 to 8.

| Part | What works after it |
|---|---|
| [00 Prove the risks](00-prove-the-risks.plan.md) | Written answers: can we read Canvas, match slides, run a local AI, reach your phone, and may we? No app yet. |
| [01a Foundation](01-canvas-connection.plan.md#part-01a-foundation) | An empty, private desktop app that starts with Windows, lives in the tray, backs itself up and can be restored |
| [01b Canvas connection](01-canvas-connection.plan.md#part-01b-canvas-connection) | Your courses come in from Canvas every hour, and you see what changed |
| [02a Reading](02-course-knowledge.plan.md#part-02a-reading-documents) | A document becomes a list of checked items, and one command scores any AI model |
| [02b Facts](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link) | One list of deadlines with sources and your corrections. A calendar link works without a token. |
| [02c Syllabus and coverage](02-course-knowledge.plan.md#part-02c-syllabus-review-hidden-deadlines-and-coverage) | You upload a syllabus, check what was read, and see what is still missing |
| [03a Calendar](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar) | Classes, exams, breaks and busy times in one calendar |
| [03b Today](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add) | One page says what is next, what is due, and what needs an answer. Quick add. |
| [04a Plan maker](04-planner.plan.md#part-04a-making-the-plan) | One button puts study blocks into your free time |
| [04b Living plan](04-planner.plan.md#part-04b-living-with-the-plan) | The plan adjusts itself, says why, and can be undone |
| [05a Messages](05-phone-and-briefs.plan.md#part-05a-messages) | A few true messages a day on your phone |
| [05b Phone](05-phone-and-briefs.plan.md#part-05b-the-app-on-the-phone) | The app on your home screen, and a simple study screen |
| [06a Library](06-materials-and-lectures.plan.md#part-06a-the-library) | Search every slide and file, down to the slide number |
| [06b Lectures](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides) | Each lecture shows its slides, reading and topic |
| [07a Attendance](07-attendance-and-catchup.plan.md#part-07a-attendance) | One tap for a missed class, and your own count against the course's rule |
| [07b Catch-up](07-attendance-and-catchup.plan.md#part-07b-catch-up) | A missed class becomes one study block with everything in it |
| [08a Chat: actions](08-chat.plan.md#part-08a-chat-that-answers-and-does) | Type "skipped bio today" and confirm the change. Simple sentences work without AI. |
| [08b Chat: explains](08-chat.plan.md#part-08b-chat-that-explains-fast-and-safe) | Chat explains a topic from your own slides |
| [09a Grades](09-grades.plan.md#part-09a-knowing-where-you-stand) | Your real grade with the working, and what you need on the final |
| [09b Grades in use](09-grades.plan.md#part-09b-grades-that-help) | A little extra time for a course below your target |
| [10a Focus and cards](10-study-mode.plan.md#part-10a-focus-sessions-notes-cards-and-reviews) | A timer beside the slides, notes, and flashcards that come back |
| [10b Exam plans](10-study-mode.plan.md#part-10b-exam-plans) | Each exam block says which topics to study, weakest first |
| [10c AI study help](10-study-mode.plan.md#part-10c-study-help-from-the-ai) | Summaries and practice questions, but only after you judged them good enough |
| [11a Login and installer](11-other-students.plan.md#part-11a-approval-official-login-and-a-program-for-others) | Only if a school agrees: official login, a signed installer, and updates that arrive by themselves |
| [11b Privacy and pilot](11-other-students.plan.md#part-11b-consent-privacy-and-the-pilot) | Only after 11a: 5 to 10 invited students on their own PCs, then a decision |

## What you must do or decide

Soonest first. Everything else has a safe default, listed under "Needs the user" at the top of each plan.

- **Now:** send the school the 0E message, since the answer can take two weeks. The app is built first, against a fake Canvas. Your token comes in after part 01b: [Tasks 11 and 12](00-prove-the-risks.plan.md).
- **00, after the Canvas test:** iPhone or Android? Is the PC on most of the day? Does the GitHub repo stay public? Find the slides of 10 lectures by hand, and write the answer lists. Install Ollama, ntfy and Tailscale (rename the PC first if its name contains yours). Read the five results and say go or stop.
- **Before 01a:** run `rustup update stable` once. Approve the new look, or the screens wait.
- **01a:** install the finished app and go through its short list. Turn on Windows device encryption. Choose a second backup folder, or none.
- **01b:** decide if the app may use the real Canvas. Compare two courses with Canvas by hand.
- **02a, 02b, 02c:** choose the AI model from the 0C results. Confirm term dates and breaks. Write down DormWay's mistakes, and all graded items of each course, to compare.
- **03a, 03b:** link your personal calendar if you want, and set quiet hours. Ask three people to try Today for five seconds. Live one normal week with it.
- **04a, 04b:** how many hours a day, and when? Follow the plan for one real week.
- **05a, 05b:** subscribe in ntfy. Course names pass through ntfy, Apple and Google: fine, or hide them? Use it for one real week, with one night with the PC off.
- **06a, 06b:** 4 GB of disk space, about 8 with backups. Check the matched slides of your real lectures once.
- **07a, 07b:** check each course's absence rule. Mark one lecture you really missed and follow its block.
- **08a, 08b:** try twenty sentences of your own on the real model.
- **09a, 09b:** work out each real grade by hand once. Set one target and undo it.
- **10a, 10b, 10c:** use the cards for two weeks. Rate the topics of one real exam. Ask if your professors allow AI study tools. Judge 50 questions, about an hour.
- **11a, 11b:** do you want to look after a program that others rely on, and what may it cost each year? The first question decides everything: can the school's Canvas log in a program without a secret inside it? You also need written answers from the school, Instructure and a legal expert, and an outside security review.

## How to build one section

1. Read the [build rules](../../.claude/build-rules.md). Every new chat loads them by itself: branches, commits, skills, reviews, and what only you can do.
2. Start one new chat for the section and say: "Build Section 1." It works on its own branch, cut from `develop`.
3. When it is merged into `develop`, read its entry in the [build log](../BUILD-LOG.md). It also says how to undo it.
4. While the new look isn't approved, a section is built and merged without its screens. They come later, in one chat for each section: "Build the screens of Section 1." ([rule 12](SHARED.md#rules-for-every-plan))
5. Plan files stay where they are. Later sections still need them.
6. Do the checks marked "by the user" yourself. They don't hold up the next section, but a section is finished only when its "Done when" list in the PRD is ticked.

**Section 0 is different.** Most of it is your own work. An AI may write the small scripts, but only you run the ones that touch Canvas, and you never paste a token or private results into a chat. If something turns out different from a plan, fix the plan first and note it in SHARED.md.
