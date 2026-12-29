# Section 6: Materials and lectures

Part of the [main PRD](../PRD.md). Depends on: Sections 2 and 3.

## Goal

Every course file is findable, and each lecture is linked to what was taught that day.

## Why it matters

Finding material is hidden work. It happens before every study session, and it is worst after a missed class, when the student does not even know what to look for. Matching lectures to slides is also the base for catch-up, exam plans and practice questions.

## Stories

- As a student, I open Tuesday's lecture and its slides, reading and recording are there.
- As a student, I search "entropy" and get the exact slide.
- As a student, when slides are posted late, they attach themselves to the right day.

## Requirements

### Library

| ID | Priority | Requirement |
|---|---|---|
| S6-01 | M | One place for all slides, documents, pages and links from every followed course |
| S6-02 | M | Search file names and the text inside PDF, PowerPoint, Word and Canvas pages, and show the page or slide number |
| S6-03 | M | Open the original in Canvas, or view it in the app |
| S6-04 | M | Show what is new since the last visit |
| S6-05 | M | Upload own notes or files, and attach them to a course or lecture |
| S6-06 | S | Recognize recording links. The app links to them, and does not download them. |
| S6-07 | S | Search by meaning: "that thing about energy spreading out" finds entropy |
| S6-08 | L | Read handwritten notes from photos |

### Matching

| ID | Priority | Requirement |
|---|---|---|
| S6-10 | M | Take the class times from Section 3, number the lectures, and attach each one's topic from the syllabus schedule |
| S6-11 | M | Match material to lectures using the clues below |
| S6-12 | M | Give each lecture one status: confirmed, likely, or not found |
| S6-13 | M | For "likely", show up to three options with the reason for each, and remember the answer |
| S6-14 | M | One file may cover several lectures, and one lecture may have several files |
| S6-15 | M | Match again when files or the schedule change. Never undo a match the user confirmed. |
| S6-16 | M | Shift the schedule when a class is cancelled or the course falls behind: "we're one lecture behind" |
| S6-17 | S | Learn each professor's habits: once two or three are confirmed, use the same pattern for the rest |
| S6-18 | S | Attach each lecture's reading, related assignment and topic |

## Matching clues, strongest first

1. The user confirmed it.
2. A date in the file name, title or module: `Lecture_10-06.pdf`.
3. A lecture number that fits the count: `Lecture 12`.
4. The module's week: "Week 6" with two lectures and two files, in order.
5. The syllabus topic matches the file's title or contents.
6. Posted within two days of the lecture. This is weak, since some professors post everything at once.

**Confirmed** needs clue 1, or clue 2 or 3 plus one more that agrees. Anything less is **likely**. If clues contradict each other, it is never confirmed. A lecture number (clue 3) "fits the count" only once the count was checked in that part of the semester, by a date or by the user: a cancelled class the app never heard of moves the numbers and the planned topics together.

## Example

> **Lecture 11 - Tue, Oct 6 - Cell membranes**
> - Slides: `Ch5_final_v2.pptx` - *likely*: matches the topic, and was posted Oct 5. [Yes] [No, show others]
> - Reading: chapter 5, pages 112-130 - *from the syllabus*
> - Recording: link in the Week 6 module - *confirmed*

## Edge cases

- All slides posted on the first day.
- One huge file for a whole unit. Point to a slide range if it can be found, and otherwise to the file.
- Files replaced with a new version under the same name.
- Labs and discussion sections, which have their own numbering.
- Slides shared as a link outside Canvas that needs another login. Link to it, and say it cannot be read.
- Professors who write on the board and post nothing. Mark the course "no slides", and stop looking every hour.
- Courses that are locked after the semester. Keep already downloaded text for the user.

## Done when

- [ ] On real courses, at least 7 in 10 lectures are matched, or the reduced version chosen in test 0B works.
- [ ] Nothing marked "confirmed" is wrong across all test courses.
- [ ] A search for a term from any slide finds that slide.
- [ ] A late-posted file attaches itself after the next sync.

## Not here

Summaries and practice questions (Section 10).
