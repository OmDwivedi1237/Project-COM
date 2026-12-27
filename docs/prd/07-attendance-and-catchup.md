# Section 7: Attendance and catch-up

Part of the [main PRD](../PRD.md). Depends on: Sections 4, 5 and 6.

## Goal

Missing a lecture creates a plan, not a mess.

## Why it matters

This is the feature the product was imagined around, and the clearest difference from DormWay. A missed class is where students start to slide: one gap makes the next lecture harder, which makes the next one easier to skip. Catching up within a day or two, with the material already found, breaks that.

## Stories

- As a student, I tap "missed it", and everything needed to catch up lands in my week.
- As a student, I know I have one absence left before I use it.
- As a student, I can see what skipping tomorrow would cost before I decide.

## Requirements

### Attendance

| ID | Priority | Requirement |
|---|---|---|
| S7-01 | M | Assume attended. Mark a class missed, excused or cancelled in one tap, and undo it. |
| S7-02 | M | Mark a past class, or several at once, such as "sick Monday to Wednesday" |
| S7-03 | M | Ask once a week, in the Sunday plan, whether anything was missed |
| S7-04 | M | Count absences against the course's limit, using that course's own rules |
| S7-05 | M | Warn when one absence is left, and when the limit is reached, with the penalty quoted from the syllabus |
| S7-06 | M | Label it as the user's own count, not the professor's record |
| S7-07 | S | Support rules such as "two lates equal one absence", and separate limits for labs |

### Catch-up

| ID | Priority | Requirement |
|---|---|---|
| S7-10 | M | Marking a class missed creates one catch-up block with the topic, slides, recording, reading and related assignments |
| S7-11 | M | Place it before the next class of that course when possible |
| S7-12 | M | Include anything announced or due that day |
| S7-13 | M | If the slides are not posted, say so, plan with the reading, keep checking, and notify once when they appear |
| S7-14 | M | Several missed classes in one course are handled in order, and spread out within the daily limit |
| S7-15 | M | Undoing "missed" removes its unfinished block |
| S7-16 | M | After two weeks, or once an exam covering it has passed, ask whether to drop it |
| S7-17 | S | Catch-up checklist: look at slides, do the reading, get a classmate's notes, check for announcements |
| S7-18 | S | Offer the professor's next office hours |
| S7-19 | S | Draft a short, honest email to the professor for the user to edit, copy and send. The app never sends it and never invents a reason. |

### Before skipping

| ID | Priority | Requirement |
|---|---|---|
| S7-20 | S | "What if I miss this one?" shows absences left, anything graded or due that day, the topic, how much catch-up time it adds, and whether an exam is near |
| S7-21 | S | It gives facts and never says "go ahead and skip". If the attendance rule is unknown, it says so first. |

## What happens when you tap "missed it"

1. The class is marked missed, and the count updates.
2. The app collects what Section 6 matched to that day.
3. The planner finds a time before the next class.
4. The phone gets one message, unless the user is already looking at the screen.
5. The block appears on Today with everything linked.
6. If something was only a "likely" match, the block says so and offers the other options.

## Example catch-up block

> **Catch up: BIO 101, Tue Oct 6 - Cell membranes** (60 min, Wed 3:00)
> 1. Slides: `Ch5_final_v2.pptx`, 34 slides
> 2. Recording: 50 min, or skim the slides first
> 3. Reading: pages 112-130
> 4. Due from this lecture: problem set 5, Friday
> - Next class builds on this: "Membrane transport", Thursday
> - You have used 2 of 3 absences (your own count)

## Edge cases

- The course has no attendance policy, or the policy is vague, such as "attendance is expected".
- Attendance is graded as points instead of a limit.
- An exam was missed. This is not a catch-up block. Show the make-up policy and the professor's contact immediately.
- A class was missed, then turns out to have been cancelled.
- Online or recorded courses with no fixed meetings. Falling behind on videos counts instead.
- The week is already full. Follow the planner's "does not fit" rules.

## Done when

- [ ] Marking a real lecture missed creates a sensible block with working links, and the phone is notified.
- [ ] The absence count matches a hand count under each course's rules.
- [ ] Late slides attach to the waiting catch-up block and notify once.
- [ ] Undo returns the plan and the count to where they were.

## Not here

Practice questions inside the block (Section 10).
