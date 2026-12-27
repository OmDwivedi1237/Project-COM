# Section 11: Opening it to others

Part of the [main PRD](../PRD.md). Depends on: the MVP and a school's approval.

## Goal

Let other students use it, properly.

## Starts only if

- the MVP met its targets for four weeks of a real semester, **and**
- a school agrees to official login (test 0E), **and**
- the user still wants to look after a program that other people rely on.

The last point is a real question. Today a bug costs the user an evening. With 50 students, it costs 50 people a deadline. Their data stays on their own PCs, but a hole in the app would still be the user's to fix, fast.

## Changed on 27 December 2026

The product is now one desktop app. So each student installs it on their own Windows PC, and no student's data ever reaches the user. The first version of this file had a server in the user's care instead. Changed for that reason: S11-10, S11-11, S11-12, S11-22, S11-23, S11-26, and step 3 of the order. No requirement was dropped.

What is lost: a student needs a Windows PC that is on most of the day. Students with only a Mac, a tablet or a phone can't take part.

## Why it is separate

A personal tool on one PC and a program for others are different products. Sharing the current version by letting friends paste in tokens is not a shortcut, because Canvas's rules forbid it. The roads kept open in the main PRD mean this section changes the outside of the app, not the inside.

## Requirements

### Access

| ID | Priority | Requirement |
|---|---|---|
| S11-01 | M | Official "Log in with Canvas", asking only for the read access the app uses |
| S11-02 | M | Renew access automatically, and explain clearly when the school removes it |
| S11-03 | M | Support more than one school, each with its own approval |
| S11-04 | M | Whatever else Instructure requires for apps used by others. Its API policy mentions a partnership subscription, so confirm the terms and any cost before building. |

### Handing it out and helping

| ID | Priority | Requirement |
|---|---|---|
| S11-10 | M | Each student installs the app on their own PC, from an installer signed with the user's certificate, and updates arrive by themselves |
| S11-11 | M | The AI runs on the student's own PC or not at all. The app says what the PC needs for it, and is useful without it. Nobody pays for AI. |
| S11-12 | M | Each student sees when their own syncs fail, and can send a report by hand. A public page names known problems. |
| S11-13 | M | A way for users to get help |

### Privacy

| ID | Priority | Requirement |
|---|---|---|
| S11-20 | M | Plain-language notice: what is stored, where, for how long, and how AI is used |
| S11-21 | M | Export and delete everything, by the user, without asking |
| S11-22 | M | Complete separation between students: nothing of one student ever reaches another student, or the user of this project. Course files are never shared, even within one course. |
| S11-23 | M | The user of this project can't read student data. A report shows its whole content before the student sends it, and holds no course data. |
| S11-24 | M | Check which student-privacy laws and school rules apply, with someone qualified |
| S11-25 | M | Independent security review before the first outside user |
| S11-26 | M | A plan for what to do and whom to tell if the app has a hole or data leaks, including how every student gets the fix |

### Getting started

| ID | Priority | Requirement |
|---|---|---|
| S11-30 | M | Setup in under 5 minutes, ending with something useful on screen |
| S11-31 | S | Start with 5 to 10 invited students at one school |

## Order

1. Written approval from one school, with its conditions.
2. Costs and responsibilities reviewed. **Stop here if they are not acceptable.**
3. Signed installer, updates and official login, with the user still the only student.
4. Security and privacy review.
5. A small invited group for four weeks.
6. Decide whether to go further.

## Open questions

- [ ] Does the school's Canvas allow a login from a program on the student's own PC, without a secret inside it? **If not, this section stops until the user decides about a small login service.**
- [ ] Free or paid? Who covers the certificate for the installer, and Instructure's terms?
- [ ] Is one school enough?
- [ ] Is the user willing to help, and to ship fixes, during finals week?

## Done when

- [ ] A small group from one approved school uses it for four weeks without anyone pasting a token.
- [ ] No student can reach another's data, confirmed by the outside review.
- [ ] Each student can leave and take or delete everything.
