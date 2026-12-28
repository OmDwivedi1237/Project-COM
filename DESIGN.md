---
name: Project COM
description: A student's days drawn as a skyline of colored blocks. Dark or light, flat, and useful first.
colors:
  frame: "#e7e6e3"
  frame-dark: "#161618"
  surface: "#fcfcfb"
  surface-dark: "#1e1e21"
  raised: "#efeeec"
  raised-dark: "#29292d"
  selected: "#fcfcfb"
  selected-dark: "#29292d"
  rule: "#dddcd8"
  rule-dark: "#323237"
  button-edge: "#d0cfcb"
  button-edge-dark: "#3b3b41"
  control-edge: "#86858b"
  control-edge-dark: "#77767d"
  ink: "#1a1a1c"
  ink-dark: "#f1f0ee"
  ink-soft: "#5c5b61"
  ink-soft-dark: "#a5a4a8"
  on-ink: "#fcfcfb"
  on-ink-dark: "#1a1a1c"
  on-course: "#1a1a1c"
  busy: "#e3e2df"
  busy-dark: "#2b2b2f"
  course-coral: "#ef897a"
  course-blue: "#74bdfb"
  course-yellow: "#f2c04e"
  course-violet: "#ae84e2"
  course-green: "#75d8af"
  course-pink: "#fc5cbc"
  course-ice: "#d0e1f8"
  course-lime: "#97b20d"
  course-none: "#9a99a0"
typography:
  time:
    fontFamily: "Geist, system-ui, sans-serif"
    fontSize: "2.75rem"
    fontWeight: 600
    lineHeight: 1
    letterSpacing: "-0.04em"
  title:
    fontFamily: "Geist, system-ui, sans-serif"
    fontSize: "1.625rem"
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "-0.025em"
  lead:
    fontFamily: "Geist, system-ui, sans-serif"
    fontSize: "1.1875rem"
    fontWeight: 500
    lineHeight: 1.4
    letterSpacing: "-0.015em"
  large:
    fontFamily: "Geist, system-ui, sans-serif"
    fontSize: "1rem"
    fontWeight: 600
    lineHeight: 1.4
  body:
    fontFamily: "Geist, system-ui, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.4
  small:
    fontFamily: "Geist, system-ui, sans-serif"
    fontSize: "0.8125rem"
    fontWeight: 400
    lineHeight: 1.4
  tiny:
    fontFamily: "Geist, system-ui, sans-serif"
    fontSize: "0.75rem"
    fontWeight: 500
    lineHeight: 1.4
rounded:
  block: "5px"
  control: "6px"
  panel: "10px"
spacing:
  gutter: "28px"
  gutter-phone: "16px"
components:
  button:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    padding: "0 14px"
    height: "34px"
  button-main:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.on-ink}"
    rounded: "{rounded.control}"
    padding: "0 14px"
    height: "34px"
  input:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    padding: "6px 10px"
    height: "34px"
  block:
    backgroundColor: "{colors.course-yellow}"
    textColor: "{colors.on-course}"
    rounded: "{rounded.block}"
    padding: "4px 9px"
  problem:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.ink}"
    padding: "10px 28px"
  float:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.panel}"
    padding: "20px 22px"
---

# Design System: Project COM

**Approved by the owner on 27 December 2026.** The look is called Skyline.

The real thing is [`styles.css`](src/web/core/styles.css) (everything shared) and [`screens.css`](src/web/core/screens.css) (what only one screen uses). Six pages show it in use: [`today.html`](docs/design/today.html), [`calendar.html`](docs/design/calendar.html), [`course.html`](docs/design/course.html), [`study.html`](docs/design/study.html), [`chat.html`](docs/design/chat.html) and [`states.html`](docs/design/states.html). Open them in a browser and copy their HTML and class names. If this file and the stylesheets disagree, the stylesheets win: then fix this file.

## Overview

**Creative North Star: "The Skyline"**

Your time is a row of buildings. Each day is a stack of blocks, a block is as tall as it is long, and its color is the course. One look says which day is full, which is free, and what moved.

Everything around the blocks is quiet: black, white and warm gray, one clear typeface, thin rules. The blocks carry all the color, so color always means a course.

The same block returns on every screen. In the calendar it sits at its hour. On the course page its width is what a part of the grade counts, and its height is the score. While studying it drains as the time runs out. In chat it shows the week as it would be. Nobody has to learn a second picture.

The look is settled. A new screen uses these parts and adds one only when none of them fits.

**Key Characteristics:**

- Blocks of time are the picture. There are no other decorations.
- Color belongs to courses. Buttons, links, warnings and the app itself are black, white and gray.
- Solid is study, tinted is a class, dashed is where something was, outlined is new or moved.
- Dark and light are equal, and both come from the same variables.
- Dense enough to see a week at once, with one large thing on each screen.

## Colors

Gray for the app, eight clear colors for courses.

Every color is one variable that holds both themes: `--ink: light-dark(#1a1a1c, #f1f0ee)`. The app follows the system's setting. Write `var(--ink)` once and both work: never a second dark rule. In the list at the top of this file, names that end in `-dark` are the dark halves, not variables.

### Neutral

| Variable | Light | Dark | Use it for |
|---|---|---|---|
| `--frame` | `#e7e6e3` | `#161618` | Around the page: title bar, navigation, the ground of a choice |
| `--surface` | `#fcfcfb` | `#1e1e21` | The page |
| `--raised` | `#efeeec` | `#29292d` | Buttons, quotes, your own chat messages, the problem line |
| `--selected` | `#fcfcfb` | `#29292d` | The current page in the navigation, the pressed part of a choice |
| `--rule` | `#dddcd8` | `#323237` | Thin rules |
| `--button-edge` | `#d0cfcb` | `#3b3b41` | The edge of a button. Its words already say that it is one |
| `--control-edge` | `#86858b` | `#77767d` | The edge of inputs and checkboxes, and the dashed scale lines |
| `--ink` | `#1a1a1c` | `#f1f0ee` | Text, the main button, focus, the line for now |
| `--on-ink` | `#fcfcfb` | `#1a1a1c` | Text on `--ink` |
| `--ink-soft` | `#5c5b61` | `#a5a4a8` | Second-level text. Class `.soft` |
| `--busy` | `#e3e2df` | `#2b2b2f` | Busy time that is no course, and loading shapes |

### Tertiary: course colors

Set `data-course` on the element or around it. The values are `coral`, `blue`, `yellow`, `violet`, `green`, `pink`, `ice` and `lime`. Give them out in this order. Without one, everything is gray (`#9a99a0`).

| Variable | What it is |
|---|---|
| `--course` | The fill, the same in both themes, always with `--on-course` (`#1a1a1c`) on it |
| `--course-tint` | 22 percent of it on the page: the fill of a class |
| `--course-ink` | It as text, dark in light and light in dark: words on a tint, dashed edges, flags |
| `--course-edge` | A darker edge in light, so pale fills stand out from white. Transparent in dark |

The first five stay apart from each other with red-green color blindness (at least 8.1 in OKLab, where 8 is the target). With all eight in use the closest pair is 6.2, which is only fine because of the next rule.

### Named Rules

**The Color and Name Rule.** A course color never stands alone. Every block, flag and dot carries the course's name in words: visible where there is room ("Chem, tonight 11:59"), else in an `.sr-only`. In a block the hidden words are the course, the length and the state: ", Stats, 1 h 15 min, class". A block without a visible time starts them with the time. On the phone, the other days on Today are only shapes: their words stay in the page for screen readers, and the whole day opens the calendar.

**The No Other Color Rule.** Nothing else has a color. Urgent is an alert icon and bold words. So red never piles up, and a course can be coral.

## Typography

**Font:** Geist (then `system-ui, sans-serif`), served by the app from `src/web/core/fonts`. It is the only family. Weights are 400, 500 and 600.

### Hierarchy

| Variable | Size | Use it for |
|---|---|---|
| `--text-time` | 2.75rem, weight 600 | The time of what is next. 3.25rem on phones and in the timer |
| `--text-title` | 1.625rem, weight 600 | `h1`. 1.5rem on phones |
| `--text-lead` | 1.1875rem, weight 500 | The one sentence a page is about, and scores in blocks |
| `--text-large` | 1rem | The name of what is next, a question, the app's answers in chat, the title of a side panel, the name of a course above what is in it |
| `--text-body` | 0.875rem | Everything else. `h2` is this size at weight 600 |
| `--text-small` | 0.8125rem | Blocks, second lines, quotes. `h3` is this size at weight 600 |
| `--text-tiny` | 0.75rem | Times in blocks, scale lines, tags. Nothing is smaller |

Use real headings in order. Paragraphs stop at `70ch`. Figures are tabular on the whole page.

### Named Rules

**The Plain Time Rule.** Write "Friday 10:00", "in 25 min", "1 h 30 min". On a screen, a time from 8:00 in the morning to 7:59 in the evening stands without am or pm, so "1:00" is the afternoon. Any other time has am, pm or a word such as "tonight 11:59". Messages to the phone and questions about a date always have am or pm. Exactly midnight follows plan 01a, Task 8. Put a single time in a `time` element with `datetime`.

## Layout

- **Window:** a title bar of 40px, the navigation at the left (212px), and the page with one rounded corner. `body` is the grid, and only `main` scrolls.
- **Narrow windows:** the title bar stays in the app at every width, because the window has no other Close button. Only the phone leaves it out. The pages in `docs/design` hide it with `.desktop-only`, which the app doesn't set.
- **Page:** `main` > `.page`. `.page-head` holds the `h1`, one line about it, and at most one choice or two buttons at the right. `--gutter` is 28px, on phones 16px.
- **Today and Course:** a large picture, and three `.panel` side by side at the foot. What is next needs no scrolling: on a long day the hours get lower, and in windows lower than 43rem the panels stand above the days. The known limit: a day of more than about 12 hours, or of about 10 together with a `.problem`, in a window under about 730px, pushes its buttons below the edge.
- **Calendar, Study, Chat:** `.split` with a `.side` of 304px (Chat 380px). These fill the window, and their parts scroll.
- **Settings, Activity, Needs you, setup:** `.column`, at most 48rem wide, with 32px between its parts.
- **Spacing:** 8px between buttons, 12px under a heading, 16px before actions, 18 to 24px inside a panel.

| Width | What changes |
|---|---|
| 85rem (1360px) | The names under the grade picture may take two lines |
| 68rem (1088px) | What stood side by side stands in one column. Today shows 7 days instead of 10. The timer stands above the slide, without the list below it. Chat leaves its side panel out |
| 60rem (960px) | The grade picture lies on its side |
| 44rem (704px) | Phone: navigation at the bottom, controls 44px high. The calendar becomes a list of days, the timer becomes a bar |
| 22rem (352px) | Times leave the narrow blocks on Today |

No screen scrolls sideways at 320px. Use `minmax(0, 1fr)` for grid columns with text.

## Elevation & Depth

The page is flat. A lighter or darker gray says what lies on what.

**Shadow Vocabulary**

- **`--float`** (`0 8px 24px rgb(0 0 0 / 0.24)`): only for things above the page, such as the command box, a menu or a dialog. Class `.float`.

**The Floating Rule.** If it scrolls with the page, it has no shadow.

## Shapes

- `--radius-block` (5px): blocks, checkboxes. `--radius-control` (6px): buttons, inputs, quotes. `--radius-panel` (10px): the corner of the page and floating things. The timer, chat messages and proposals have 8px.
- Borders are 1px, dashed ones 1.5px. The line for now is 2px.
- A course dot is a small rounded square, like a block seen from far away.
- Icons are outlines on an 18 by 18 grid with a 1.6px stroke, round ends and no fill: `<svg class="icon" aria-hidden="true">`. They take the color of the text. Reuse the ones in `docs/design`.

## Components

### Blocks

The signature part: `.block`, inside something with `data-course`. First a `span` with the name, then a `small` with the time.

| Class | Looks | Means |
|---|---|---|
| `.block` | Solid | Study time |
| `.is-class` | Tinted | A class or an exam, fixed by the school |
| `.is-gone` | Dashed, empty | Where it was before it moved, or what was missed or will go |
| `.is-new` | A 2px outline | New, or moved here. Also the chosen one |
| `.is-busy` | Gray | Busy time that belongs to no course |

What a look means also stands in words: `<span class="sr-only">, class</span>`. A block that opens something is an `a` or a `button`.

**The Skyline** (`.skyline` > `article.day`): `--hours` on a block sets its height, `--hour` on the skyline is the height of one hour. `--most` on the skyline is the longest day in hours, and makes the hours lower when a day is longer than 6. The skyline is a `role="group"` with a label. The first in the HTML is the lowest, so a day reads from morning up to evening. The `.day-name` stands below, opens that day, and says in hidden words how much is planned (", 5 h 15 min planned"). `.flag` on top is what is due. `.now-line` is now. `.scale` is a line for 6 hours to compare days with. **It is not the study limit**, because classes don't count for that.

**The week** (`.week`): each day is a `section.week-column` with its heading, what is due, and its blocks. The scale of hours is hidden from screen readers. `--start` on a block counts hours from the first line, `--hours` is its length, and `--day-hours` says how many hours the grid shows. Blocks under an hour get `.is-short`. On the phone `.agenda` takes its place, with the same blocks in a list.

**The grade picture** (`.grade`): `--weight` is the width, `--score` the height, both in percent. Dashed is what is still needed, `.grade-goal` the line of the next grade. A part of 5 percent or less gets `.is-thin`, without words beside the number. The sentence above it always says the same in words. Grades appear on the course page only ([plan 09](docs/plans/09-grades.plan.md)).

**The timer** (`.timer`): `--left` is the percentage that remains. The words stand twice, and the second copy is `aria-hidden`.

### Buttons and choices

| Class | Use it for |
|---|---|
| `.button` | Every action. The edge gets stronger under the pointer |
| `.button .button-main` | The one main action. At most one in each view |
| `.button .button-icon` | Only an icon, with an `aria-label` |
| `.choice` | Two to four views of the same thing. A `role="group"` with a label, and `aria-pressed` on each button |
| `.check` | An `input type="checkbox"` with a label or `aria-label` |

Not available: `disabled`. While saving: `aria-disabled="true"`, the words change to "Saving...", and the code ignores clicks. Both turn dashed. Put buttons side by side in `.actions`. A link that acts as a button is an `a` with the same classes. After "Done" the row stays where it is and offers Undo.

### Inputs

`.fields` on the form, `.field` around a label and an `.input`. For an error set `aria-invalid="true"`, and add a `.field-error` with the alert icon and words that say what to do, connected by `aria-describedby`.

### Navigation

`.nav` with `aria-current="page"`. On the PC: the screens, the courses with their next due day, and at the foot Settings and when Canvas was last read (it opens Activity). `.count` says how many questions wait. **Show only what exists already**: a section adds its screens when it builds them.

On phones the same `.nav` is the bar at the bottom, never with more than five items. In the end: Today, Calendar, Study, Chat, More. Until Study and Chat exist, Needs you and Add stand in their places. Until Today exists, it holds what there is: Courses and Settings. Settings then stays an ordinary `.nav-end`, because that is only hidden once `.nav` has a `.phone-only` item. The last sync stands in Settings on the phone, so its line in `.nav` gets `.desktop-only`. `.desktop-only` and `.phone-only` hide the rest. `.button-icon.phone-only` in the head of Today is quick add once Study is there.

Every page starts with the skip link, `<a class="skip" href="#content">`.

### The title bar and the command box

The window draws its own title bar: the name, the command box in the middle, and minimize, maximize and close. Dragging works on the empty parts. The rules for this are in [SHARED.md, A9](docs/plans/SHARED.md#a9-permissions-csp-and-what-the-web-side-may-do). In a browser on the PC the three buttons are left out.

`.command` opens a `.float` in the middle of the window, also with Ctrl K. Its words name only what works so far: first "Add something", later "Ask, add or find anything".

### Lists and quotes

`ul.rows` for every list of things: a `div` with `b` and `small`, then a dot, one button, or `.actions` with two. Two buttons go below the words when there is no room beside them. What a button opens is `.fields` inside the same `li`, below the row and as wide as it: words, fields, the error, then its buttons with Cancel last. The keyboard starts at its first field, or at the words if something is deleted. While its request runs, Cancel and the button that opened it are `aria-disabled`. How it went is a `p` below the row whose button was pressed. An error has an `id`, and its field names it in `aria-describedby`. `.quote` with a `cite` shows where a fact comes from. `.course` is a dot and the course's name, above a title.

- `.short-name`: an `.input` in a row of `ul.rows`, for the name that the student gives a thing. On the phone it stands below the words.
- `.followed`: a course on the Courses page. Its dot and name, what was read in a sentence, `ul.rows` with the last 5 changes, and a `.button` each for all changes and for its files. A row of a file has a link and one button.
- `.save-bar`: the main button and how it went, at the foot of a long list. It stays in view while the list scrolls.
- `.step-drawing`: our own drawing of where to press in another program, in grays and `--ink`. Never a copy of its screen or logo.

### Messages, empty and loading

- `.problem`: old data or a lost connection, first thing in `main`, above the page. What broke, how old the data is, one way to fix it. `StatusLine` from the plans is this part: one `.problem` for each problem, the most serious first, inside one `aria-live="polite"`. With no problem it shows nothing here, and the words are in the last line of `.nav`, such as "Synced 12 min ago". Until Activity exists, that line opens Settings.
- `.urgent` on a second line: alert icon and bold words, for what the student must act on now.
- `.tag`: "Maybe" and "AI-generated".
- Something that can't be undone, such as "Delete everything", is a `.field` right in the page: what goes away, the word to type, then the button. No dialog.
- Empty: one plain sentence. No picture.
- `.waiting`: gray shapes without movement, in a `role="status"` with an `aria-label`.

### Chat

`.mine` is a gray box at the right, `.reply` is plain text. A change is a `.proposal`: a list with checkboxes and one main button. Nothing is saved before that button. On the PC the side panel shows the week as it would be, as a small skyline.

### Access and settings

- **Focus:** a 2px outline in `--ink`, 2px away. Never remove it.
- **`hidden`** works on every part. Use it instead of a new class.
- **High contrast mode:** the system replaces the colors. Blocks, dots, the timer and slides keep theirs, because fill carries meaning there.
- **Reduced motion:** the only motion is a change of a button's edge and fill (`--quick`, 120ms). It turns off when the system asks for less.
- **Security policy:** it blocks `style="..."` in HTML, `<style>` blocks, and files from other sites. The pages in `docs/design` use `style` only for numbers such as `--hours`, and for the slide in `study.html`, which stands for a picture. In the app these go through React's `style` prop, which is allowed: `style={{ "--hours": 1.25 }}`.

### Not designed yet

- the month and the semester in the calendar, and "Month" on Today
- the filters in the calendar, and the dialog that shows a block on the phone
- the results in the command box, the page behind More, menus and dialogs (only `.float` exists)
- Library and Rules, beyond `.rows`
- review cards and practice questions

To add a part:

1. Check that no part above fits.
2. Build it with the existing variables, in `screens.css` if one screen needs it, else in `styles.css`. No new colors, sizes or fonts.
3. Show it in `states.html` or its own page in `docs/design`, with made-up data.
4. Look at it in light and dark at 1376, 1280, 1100, 1000, 720, 390 and 320px, in a window 600px high, with long names, a day of 11 hours and an empty one, with the keyboard, and in high contrast mode.
5. Add it here, and take it off the list above.

The color ramps in `.impeccable/design.json` are only for the design tool's own panel. Don't use them in the app.

## Do's and Don'ts

### Do:

- **Do** show time as blocks, with the same meaning everywhere.
- **Do** use the variables for every color and text size.
- **Do** say why something moved, and where a fact comes from.
- **Do** make every touch target 44px high on phones, except checkboxes (24px, with a larger area around them) and the parts of a choice (38px).
- **Do** write short, plain words with real times and numbers.

### Don't:

- **Don't** give a color to anything that isn't a course.
- **Don't** use gradients, glow or glass effects.
- **Don't** build stat tiles or a wall of cards.
- **Don't** put small decorative labels above headings. The course name above a title is not one: it says whose page it is.
- **Don't** use emoji as icons.
- **Don't** put a shadow on anything that isn't floating.
- **Don't** show grades outside the course page.
- **Don't** show a guess as if it were certain, or make the student feel guilty.
