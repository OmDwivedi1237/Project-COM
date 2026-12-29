# Section 0: Prove the risky parts

Part of the [main PRD](../PRD.md). Depends on: nothing.

## Goal

Find the deal-breakers before building anything. Every experiment here is throwaway: the result is a written answer, not a feature.

## Why it comes first

The product rests on five guesses. If one is wrong, it is far cheaper to learn it now than after months of work. This section exists so the user is never stuck after development with something that cannot work.

## The tests

### 0A. Canvas reach

**Question:** what can this student's token actually read?

**Do:** for every current course, and last semester's courses if they are still open, try to read:
- course details, term dates and the Canvas syllabus page
- assignments, with due dates, descriptions and the student's own submission status
- modules and what is in them
- files, including courses where the professor hid the Files page
- pages, announcements and calendar events
- grade weights and the student's current scores
- links to recordings and outside homework sites

**Write down:** a table of course by data type, marked readable, blocked or empty. Also note how each professor organizes the course, since this shapes Sections 2 and 6.

**Pass:** each type is readable, or we know exactly which courses block it.
**If it fails:** blocked types rely on uploads, and the affected features say so.

### 0B. Slide matching

**Question:** can a lecture date be turned into the right slides?

**Do:** take 10 real lectures from last semester, across at least 3 courses, and find their slides by hand. Note what gave it away: module title, file name, date posted, or the syllabus topic. If those courses are closed, use the first weeks of the new semester.

| Found | Then |
|---|---|
| 7 or more | Build Section 6 as written |
| 4 to 6 | The user picks from suggestions, and automatic matching comes later |
| Under 4 | Catch-up is built around syllabus topics, readings and uploaded notes |

### 0C. Local AI

**Question:** can a small model on this PC read real documents reliably?

**Do:** collect at least 4 real syllabi of different styles, and make the correct answer list for each by hand. Test two or three models on:
- pulling out exams, graded items, weights and policies
- spotting a deadline hidden inside a long assignment description
- spotting a date change in an announcement
- writing five practice questions from one slide deck

**Measure:** items found, items invented, seconds per document, seconds until a short chat answer starts (Section 8 aims for about 3), and whether the PC stays usable while it runs.

**Pass:** every exam and graded item is found or flagged as uncertain, and every date comes with a quote that really appears in the file.
**If it fails:** try a larger local model, then ask the user about a cloud model. Weak practice questions alone do not fail this test, since they only affect Section 10.

The hand-made answers are kept. They become the permanent scoring set for any future model.

### 0D. Phone loop

**Question:** can the phone be reached when the PC is not perfectly available?

**Do:**
1. Queue a notification for an hour later, put the PC to sleep, and see if it arrives on time.
2. Queue one, then cancel it. Queue one, then replace it.
3. Open a test page hosted on the PC from the phone on campus wifi, and on mobile data.
4. Tap a button in a notification and see if the PC receives it.
5. Let the PC restart, and see if everything comes back without help.

**Pass:** all five work.
The product became one desktop app on 27 December 2026. It starts when the user signs in, not before. So test 5 passes if everything is back after signing in, and it also notes whether Windows signs in by itself after an update.

**If it fails:** messages that were queued ahead and the phone's kept copy of Today still work with the PC off. If that is not enough, the user keeps the PC awake longer. A server is no way out any more: it would need a second version of the app.

### 0E. School answer

**Question:** what does the school allow?

**Do:** send this to the school's Canvas support. The user sends it, not the app.

> Hi, I'm a student building a personal, read-only study planner. It is a small program on my own computer that reads my courses through the Canvas API, and an AI model on that same computer helps read the syllabi. Two questions:
> 1. May I use my own Canvas access token to read my own course data for personal use?
> 2. If other students wanted to use it later, would the school consider approving an app with official Canvas login and read-only access? What is the process?

| Answer | Then |
|---|---|
| Personal use is fine | Continue as planned |
| Personal use is refused | Start from the calendar link and uploads. Sections 1 and 2 shrink, and Section 6 relies on uploads. |
| Official login is possible | Record the requirements in Section 11 now |
| Official login is refused | Section 11 is dropped, or tried at another school |
| No answer in two weeks | Ask once more, and record that the question is still open |

## Before starting

- Clear the old code from the repo, with the user's explicit OK. It stays in git history.
- Write down two answers: is the phone an iPhone or an Android, and is the PC on most of the day and with the user during the semester?

## Done when

- [ ] Every test has a written result.
- [ ] The main PRD and the affected section files match those results.
- [ ] The user has seen the results and agreed to continue.
