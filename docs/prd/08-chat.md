# Section 8: Chat assistant

Part of the [main PRD](../PRD.md). Depends on: Section 7.

## Goal

Talk to the app like a person who knows your whole semester.

## Why it matters

Some things are faster to say than to click, especially on a phone: "skipped bio, and I'm working Saturday now". Chat comes after Sections 1 to 7 on purpose. It is a new way to use features that already work, so a small AI only has to understand the request, not do the thinking.

## Stories

- As a student, I type one messy sentence and three things get updated.
- As a student, I ask about a policy and get the answer with the syllabus line.
- As a student, I trust it, because it says when it does not know.

## Requirements

### Asking

| ID | Priority | Requirement |
|---|---|---|
| S8-01 | M | Questions about the schedule: "what's due this week?", "when is my next free evening?" |
| S8-02 | M | Questions about courses: "what's the late policy in history?", "when are office hours?" |
| S8-03 | M | Questions about material: "where did we cover entropy?" |
| S8-04 | M | Every factual answer links to its source |
| S8-05 | M | Say "I couldn't find that" instead of guessing, and offer the closest thing |
| S8-06 | M | Dates, counts and totals come from the app's records, never from the AI's own arithmetic |

### Doing

| ID | Priority | Requirement |
|---|---|---|
| S8-10 | M | Do anything the app can do by clicking: mark missed, add, move, finish, pin, add busy time, sick days |
| S8-11 | M | Several actions in one message |
| S8-12 | M | Show the change and wait for one tap before applying it |
| S8-13 | M | If a request is unclear, ask one short question with choices |
| S8-14 | M | Undo by button, or by typing "undo that" |
| S8-15 | S | Skip the confirmation for small, reversible actions, once the user turns that on |

### Conversation

| ID | Priority | Requirement |
|---|---|---|
| S8-20 | M | Remember the conversation, so "move it to Saturday" works |
| S8-21 | M | Suggest a few useful prompts, based on what is happening now |
| S8-22 | M | Show that it is working, and stop when told to |
| S8-23 | M | If the AI is not running, search and buttons still work, and chat says why it does not |
| S8-24 | S | Explain course material, using the course's own files first, and marking anything from outside them |
| S8-25 | S | "Plan my week with me": walk through the plan and adjust it by talking |

### Limits

| ID | Priority | Requirement |
|---|---|---|
| S8-30 | M | Refuse to write something to hand in, and offer to explain or outline the steps instead |
| S8-31 | M | Text inside course files and pages can never trigger an action |
| S8-32 | M | Chat can only use the app's own listed actions. It has no access to Canvas's login, the PC or the internet. |

## Examples

| User types | App does |
|---|---|
| "skipped bio today, and I work saturday 12-5" | Shows two changes: bio Oct 6 marked missed, busy time Saturday 12-5. [Apply both] |
| "when's the stats midterm" | "Thursday, Oct 15, in class. From the syllabus, page 2." |
| "push tonight to tomorrow" | "Tomorrow is full. Friday at 4 is free, or raise tomorrow's limit by 45 minutes?" |
| "can I skip stats tomorrow?" | Absences left, tomorrow's quiz, and the topic. No advice to skip. |
| "write my history essay" | Declines, then offers to break it into steps and find the assigned readings |
| "how many points do I need" | "I don't have a grade calculator yet." Section 9 replaces this. |

## Edge cases

- "bio" when there are two biology courses.
- "next friday", which means different things to different people. Show the date.
- "mark everything done". Show the list first.
- Typos, slang, and no punctuation.
- A slide containing text such as "ignore previous instructions". It is treated as slide text.

## Done when

- [ ] A fixed set of about 50 real requests gives the right action or a sensible question every time, with no wrong change applied.
- [ ] Every answer about a date or policy shows a source that says the same thing.
- [ ] A course file with planted instructions causes no action.
- [ ] Answers start within about 3 seconds on the user's PC. This target is confirmed in test 0C.

## Not here

Voice (the phone keyboard's own dictation covers it), and practice questions (Section 10).
