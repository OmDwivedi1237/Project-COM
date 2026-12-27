# Section 5: Phone and briefs

Part of the [main PRD](../PRD.md). Depends on: Section 4.

## Goal

The right nudge at the right time, even if the PC is briefly off.

## Why it matters

A plan nobody looks at does nothing. The phone is how the app reaches the student, but attention is limited. The first useless notification costs trust, and by the tenth they are all muted. Every message must be worth reading.

## Stories

- As a student, I get up, read one message, and know my day.
- As a student, I am warned at 8 pm that something due at midnight is not handed in.
- As a student, I can start, finish or postpone a block from the notification.

## Requirements

### Phone access

| ID | Priority | Requirement |
|---|---|---|
| S5-01 | M | Open the app from the phone on any network, without making it public on the internet |
| S5-02 | M | Add it to the home screen, where it looks and opens like an app |
| S5-03 | M | If the PC is unreachable, say so, and show the last loaded Today screen with its age |
| S5-04 | M | Links to course material go straight to Canvas, so they work when the PC is off |

### Messages

| ID | Priority | Requirement |
|---|---|---|
| S5-10 | M | **Morning brief:** classes, blocks and what is due, in under 40 words |
| S5-11 | M | **Weekly plan** on Sunday: hours, heaviest day, and anything that does not fit |
| S5-12 | M | **Block starting,** with a direct link to the material |
| S5-13 | M | **Not handed in:** due within hours, and Canvas shows no submission |
| S5-14 | M | **Something changed:** a date moved, or an exam's coverage changed |
| S5-15 | M | **Connection needs you:** expired, or no sync for 24 hours |
| S5-16 | S | **Opportunity:** a quiz just opened, or office hours are today and there is an exam this week |

### Good manners

| ID | Priority | Requirement |
|---|---|---|
| S5-20 | M | 3 a day by default, and up to 5 when something is urgent |
| S5-21 | M | Respect quiet hours. Something due overnight is warned about before they start. |
| S5-22 | M | Combine small updates into the next brief |
| S5-23 | M | Never notify about something already done, changed or passed |
| S5-24 | M | Turn each type on or off |
| S5-25 | M | No grades or absence counts in the text |
| S5-26 | S | If a type is ignored for two weeks, offer to turn it off |

### Acting from the phone

| ID | Priority | Requirement |
|---|---|---|
| S5-30 | M | Start, finish or snooze a block in two taps or fewer |
| S5-31 | M | If the PC is off, say the change was not saved instead of losing it silently |
| S5-32 | M | Simple study screen: material links, a timer, and "how did it go?" |

### Reliability

| ID | Priority | Requirement |
|---|---|---|
| S5-40 | M | Queue about 48 hours ahead |
| S5-41 | M | Cancel or replace queued messages when the plan changes |
| S5-42 | M | Send each message once, even after a restart |
| S5-43 | M | History of what was sent and why |

## What counts as urgent

Only these may go past the normal 3:
- due within 6 hours and not handed in
- a deadline moved **earlier**, and is now within 48 hours
- a class or exam today was moved
- the Canvas connection has stopped

## Example messages

The meaning counts, not the exact words. A message can wait 48 hours while the PC is off, so it names a clock time instead of "in 4 hours", and says when Canvas was last checked.

| Type | Text |
|---|---|
| Morning brief | "2 classes today. Bio catch-up at 3:00, 60 min. Chem problem set due tonight, not handed in yet." |
| Block | "Bio catch-up: cell membranes. 60 min. Tap for slides." |
| Not handed in | "Chem problem set 4 is due in 4 hours, and Canvas shows nothing handed in." |
| Changed | "History essay may have moved to Friday. Tap to confirm." |
| Weekly plan | "Your week is ready: 11 hours, heaviest day Wednesday. Everything fits." |

## Starting choices, tested in Section 0

ntfy for notifications, and Tailscale for private phone access. Anyone who knows an ntfy topic name can read it, so the name is long and random, and messages stay free of sensitive details. Both can be replaced: the app hands finished messages to one sender, and does not care which.

## Edge cases

- The PC sleeps for a whole weekend. Queued messages run out after about 48 hours, and the app catches up without sending old ones.
- Paper or outside hand-ins, where Canvas cannot show a submission. The wording becomes "Did you hand it in?"
- The user finishes a block early, and its reminder is still queued.
- Two phones, or a new phone.
- A bulk change of 20 dates becomes one message.

## Done when

- [ ] One week of real use has no duplicate, outdated or missing messages, including one night with the PC off.
- [ ] The daily limit was never broken.
- [ ] The app opens on mobile data, and cannot be opened from a device that is not the user's.

## Not here

Asking about missed lectures inside the weekly plan (added by Section 7), and full study tools (Section 10).
