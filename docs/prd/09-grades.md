# Section 9: Grades

Part of the [main PRD](../PRD.md). Depends on: Sections 2 and 4.

## Goal

Know where you stand, what it takes, and where an extra hour matters most.

## Why it matters

Canvas often shows a misleading number: it may ignore ungraded work, or not know the real weights. Students then worry about the wrong course. DormWay has a what-if calculator. This goes further by letting grades guide the plan.

## Stories

- As a student, I know what I need on the final for the grade I want.
- As a student, I see which course needs me most this week.
- As a student, I notice that a zero is a missing hand-in before it is too late.

## Requirements

### Knowing

| ID | Priority | Requirement |
|---|---|---|
| S9-01 | M | Read scores from Canvas, where the professor shows them |
| S9-02 | M | Calculate the current grade from the reviewed weights, and show the working |
| S9-03 | M | Support weighted groups, points, dropped lowest scores and extra credit |
| S9-04 | M | If the result differs from Canvas, show both and the likely reason |
| S9-05 | M | Use the course's own letter-grade cutoffs. If unknown, use common ones and say so. |
| S9-06 | M | Enter or correct a score by hand |
| S9-07 | S | Show how the grade changed over the semester |

### Planning ahead

| ID | Priority | Requirement |
|---|---|---|
| S9-10 | M | "What do I need?" Pick a target grade, and see the average needed on what is left |
| S9-11 | M | Say plainly when a target is already safe, or no longer possible |
| S9-12 | M | What-if: try scores without touching the real ones |
| S9-13 | M | Set a target grade for each course |

### Using it

| ID | Priority | Requirement |
|---|---|---|
| S9-20 | M | Give the planner a gentle push toward courses below their target, with the reason shown |
| S9-21 | M | Flag a zero or "missing" mark while the late policy still allows a hand-in |
| S9-22 | S | Compare the payoff: "an hour on chem is worth more than an hour on history this week" |
| S9-23 | S | New grade message that says a grade arrived, without the grade itself |
| S9-24 | S | GPA estimate for the semester, entered credits included |

## Example

> **CHEM 101** - currently 84.2% (B), based on 55% of the course
> - Target: B+ (87%)
> - You need an average of **90.4%** on the rest: midterm 3 (15%), final (25%), homework (5%)
> - If you get 85% on midterm 3, you need 93.1% on the final and homework together
> - Canvas shows 86.1%, because it does not count your missing quiz 3

## Edge cases

- The professor hides scores or totals.
- Weights are unknown, or do not add up to 100%.
- A group with no grades yet.
- "Your final replaces your lowest midterm."
- Curves. The app does not guess them, and says the result is before any curve.
- Pass/fail and ungraded courses.
- A dropped course.

## Done when

- [ ] For each real course, the calculated grade matches a hand calculation.
- [ ] Differences from Canvas are explained.
- [ ] Setting a target changes the plan in a way the user can see and undo.
- [ ] No grade appears in any notification.

## Not here

Predicting grades with AI, comparing with classmates, and planning across several years.
