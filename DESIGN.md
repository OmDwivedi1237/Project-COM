---
name: Project COM
description: A student's day drawn as a transit timetable, flat, calm and easy to read.
colors:
  ground: "#f2f6f4"
  ground-dark: "#101614"
  surface: "#ffffff"
  surface-dark: "#1a2220"
  ink: "#14201c"
  ink-dark: "#e8eeeb"
  ink-soft: "#4a5a54"
  ink-soft-dark: "#a6b4ae"
  rule: "#d0dad6"
  rule-dark: "#2f3a36"
  control-edge: "#71817a"
  control-edge-dark: "#7a8a83"
  shell: "#12382e"
  shell-dark: "#0b2720"
  on-shell: "#f3f8f6"
  on-shell-soft: "#bcd0c8"
  action: "#14503f"
  action-dark: "#8fd3ba"
  action-hover: "#0d3b2e"
  action-hover-dark: "#b0e4d1"
  on-action: "#ffffff"
  on-action-dark: "#0c2019"
  urgent: "#983200"
  urgent-dark: "#ffb48c"
  urgent-tint: "#fdeee5"
  urgent-tint-dark: "#38211a"
  on-course: "#ffffff"
  course-blue: "#1f5fbf"
  course-blue-line-dark: "#7fb0ff"
  course-teal: "#0b6b7a"
  course-teal-line-dark: "#5cc3d3"
  course-green: "#2a7036"
  course-green-line-dark: "#7cc98a"
  course-olive: "#635d10"
  course-olive-line-dark: "#c9c05a"
  course-brown: "#885224"
  course-brown-line-dark: "#dda375"
  course-magenta: "#ab2970"
  course-magenta-line-dark: "#f08abf"
  course-violet: "#6845b3"
  course-violet-line-dark: "#b79cf5"
  course-slate: "#4c5b70"
  course-slate-line-dark: "#a7b6cc"
typography:
  time:
    fontFamily: "Figtree, system-ui, sans-serif"
    fontSize: "3.5rem"
    fontWeight: 700
    lineHeight: 1
    letterSpacing: "-0.02em"
  title:
    fontFamily: "Figtree, system-ui, sans-serif"
    fontSize: "1.75rem"
    fontWeight: 700
    lineHeight: 1.25
  heading:
    fontFamily: "Figtree, system-ui, sans-serif"
    fontSize: "1.375rem"
    fontWeight: 700
    lineHeight: 1.25
  row:
    fontFamily: "Figtree, system-ui, sans-serif"
    fontSize: "1.125rem"
    fontWeight: 600
    lineHeight: 1.25
  body:
    fontFamily: "Figtree, system-ui, sans-serif"
    fontSize: "1rem"
    fontWeight: 400
    lineHeight: 1.5
  small:
    fontFamily: "Figtree, system-ui, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.5
rounded:
  tag: "4px"
  control: "6px"
  panel: "10px"
spacing:
  "1": "0.25rem"
  "2": "0.5rem"
  "3": "0.75rem"
  "4": "1rem"
  "6": "1.5rem"
  "8": "2rem"
  "12": "3rem"
components:
  button:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    padding: "0.25rem 1rem"
    height: "2.5rem"
  button-main:
    backgroundColor: "{colors.action}"
    textColor: "{colors.on-action}"
    rounded: "{rounded.control}"
    padding: "0.25rem 1rem"
    height: "2.5rem"
  button-main-hover:
    backgroundColor: "{colors.action-hover}"
    textColor: "{colors.on-action}"
  input:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    padding: "0.25rem 0.75rem"
    height: "2.5rem"
  next:
    backgroundColor: "{colors.course-blue}"
    textColor: "{colors.on-course}"
    rounded: "{rounded.panel}"
    padding: "1.5rem"
  tag-urgent:
    backgroundColor: "{colors.urgent-tint}"
    textColor: "{colors.urgent}"
    rounded: "{rounded.tag}"
    padding: "0.05em 0.5em"
  problem:
    backgroundColor: "{colors.urgent-tint}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    padding: "0.75rem 1rem"
  float:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.panel}"
    padding: "1.5rem"
---

# Design System: Project COM

The real stylesheet is [`src/web/core/styles.css`](src/web/core/styles.css). Open [`today.html`](docs/design/today.html) and [`states.html`](docs/design/states.html) in a browser to see it in use, and copy their HTML. If this file and the stylesheet disagree, the stylesheet wins: then fix this file.

## Overview

**Creative North Star: "The Transit Timetable"**

The day is a line you travel, not a dashboard you monitor. Times stand in a column, a colored line runs down the page, and a stop marks where something starts. One large panel says what is next, where and when.

The look is flat, calm and exact: a cool, pale ground, a dark spruce bar, one clear typeface, and one flat color for each course. Most of a screen is text on the ground, separated by space and thin rules. Color carries meaning, so there is little of it.

The look is settled. A new screen uses these parts and tokens, and adds a part only when none of them fits.

**Key Characteristics:**

- What is next is the largest thing on Today.
- Lists have thin rules between rows, not a card around each item.
- Each course has one flat color, always next to its name.
- Light and dark are equal, and both come from the same tokens.
- Only floating things have a shadow.

## Colors

Cool greens and greys for the app, one flat color for each course, and one rust color for what is urgent.

Every theme color is one CSS variable that holds both values: `--ground: light-dark(#f2f6f4, #101614)`. The app follows the system's setting through `color-scheme: light dark` on `:root`. So write `var(--ink)` once and both themes work. Never write a second dark rule or a `prefers-color-scheme` query for colors. In the list at the top of this file, names that end in `-dark` are the dark halves, not separate variables.

### Primary

| Variable | Light | Dark | Use it for |
|---|---|---|---|
| `--action` | `#14503f` | `#8fd3ba` | Links, the main button, the focus ring, the Now marker |
| `--action-hover` | `#0d3b2e` | `#b0e4d1` | The same things under the pointer |
| `--on-action` | `#ffffff` | `#0c2019` | Text on `--action` |
| `--shell` | `#12382e` | `#0b2720` | The navigation bar only |
| `--on-shell` | `#f3f8f6` | `#f3f8f6` | Current and hovered items in the bar |
| `--on-shell-soft` | `#bcd0c8` | `#bcd0c8` | The other items in the bar |

### Secondary

| Variable | Light | Dark | Use it for |
|---|---|---|---|
| `--urgent` | `#983200` | `#ffb48c` | Urgent words, problems and field errors |
| `--urgent-tint` | `#fdeee5` | `#38211a` | The background behind them |

### Tertiary: course colors

Set `data-course` on the element. It sets two variables:

- `--course` is a fill. It is the same in both themes and carries white text. Only `.next` uses it.
- `--course-line` draws lines and dots. It equals `--course` in light and gets brighter in dark.

| `data-course` | `--course`, and the line in light | `--course-line` in dark |
|---|---|---|
| `blue` | `#1f5fbf` | `#7fb0ff` |
| `teal` | `#0b6b7a` | `#5cc3d3` |
| `green` | `#2a7036` | `#7cc98a` |
| `olive` | `#635d10` | `#c9c05a` |
| `brown` | `#885224` | `#dda375` |
| `magenta` | `#ab2970` | `#f08abf` |
| `violet` | `#6845b3` | `#b79cf5` |
| `slate` | `#4c5b70` | `#a7b6cc` |

Without `data-course`, both variables have the slate values. Use that for a course with no color yet.

### Neutral

| Variable | Light | Dark | Use it for |
|---|---|---|---|
| `--ground` | `#f2f6f4` | `#101614` | The page |
| `--surface` | `#ffffff` | `#1a2220` | Buttons, inputs, the quiet panel, floating things |
| `--ink` | `#14201c` | `#e8eeeb` | Normal text |
| `--ink-soft` | `#4a5a54` | `#a6b4ae` | Second-level text: rooms, reasons, sources. Class `.soft` |
| `--rule` | `#d0dad6` | `#2f3a36` | Thin rules, free time on the day line, loading shapes |
| `--control-edge` | `#71817a` | `#7a8a83` | The edge of a button or input |

### Named Rules

**The Color and Name Rule.** A course color comes only from `data-course`, and the course's name always stands with it. In a list, use `.course`. On the day line and in the Next panel, the name is in the words, such as "Stats lecture".

**The Urgent Rule.** Urgent is a color, an icon and words together, never color alone. Keep it for something the student must act on now, so that red never piles up.

## Typography

**Font:** Figtree (then `system-ui, sans-serif`), served by the app from `src/web/core/fonts`. It is the only family. Weights are 400, 600 and 700.

### Hierarchy

| Role | Size | Weight | Line height | Use it for |
|---|---|---|---|---|
| `--text-time` | 3.5rem, on phones 2.75rem | 700 | 1 | The time in `.next`, nothing else. Tracking is -0.02em |
| `--text-title` | 1.75rem | 700 | 1.25 | `h1`, and what is next (line height 1.2) |
| `--text-heading` | 1.375rem | 700 | 1.25 | `h2`, one for each part of a screen |
| `--text-row` | 1.125rem | 600 | 1.25 | `h3`, the title of a row, stop or question |
| `--text-body` | 1rem | 400 | 1.5 | Everything else |
| `--text-small` | 0.875rem | 400 | 1.5 | Sources and side notes (`.small`, `.quote`). Tags and the count use it at 700 |

Use real headings in order. The elements already have the right size. Paragraphs stop at `70ch`.

### Named Rules

**The Timetable Rule.** Write times with am or pm: "11:00 am", "tonight 11:59 pm", "Tue 4:10 pm". Write lengths as "45 min" or "2 h 45 min", and dates as "Mon Oct 12". Put times in a `time` element with `datetime`. The page uses tabular figures, so times line up in a column. Only the large time in `.next` turns them off.

## Layout

- **Page:** `.page` on `main`, at most 76rem wide and centered. Padding is 1.5rem on top, 2rem at the sides and 3rem below.
- **Top of a page:** `.page-head` holds the `h1`, the age of the data in `.soft`, and at most one short form, which moves to the right.
- **Spacing:** use `--space-1` (0.25rem), `--space-2` (0.5rem), `--space-3` (0.75rem), `--space-4` (1rem), `--space-6` (1.5rem), `--space-8` (2rem) and `--space-12` (3rem). Keep things that belong together 0.25 to 1rem apart, and parts of a screen 2 to 3rem apart.
- **Today:** `.today` is a grid of 3 to 2 columns. Next and the day are on the left, Due and Needs you on the right. If nothing is due, leave the `.due` section out and Needs you moves up.

Two breakpoints, both `max-width`:

| Width | What changes |
|---|---|
| 60rem (960px) | `.today` becomes one column, in the order of the HTML: Next, Due, the day, Needs you |
| 44rem (704px) | Phone: the bar moves to the bottom, controls grow to 2.75rem (44px), side padding is 1rem |

No screen scrolls sideways at 320px. In a grid, use `minmax(0, 1fr)` for text, and `overflow-wrap: anywhere` for titles that come from Canvas.

## Elevation & Depth

The page is flat. Space and thin rules separate things. `--surface` lifts a control or panel from the ground without a shadow.

**Shadow Vocabulary**

- **`--float`** (`0 8px 24px rgb(10 30 24 / 0.18)`): only for things that lie above the page, such as the quick add form, a menu or a dialog. Use the class `.float`.

**The Floating Rule.** If it scrolls with the page, it has no shadow.

Layers in use: the phone bar has `z-index: 2`, the skip link 3.

## Shapes

- `--radius-control` (6px): buttons, inputs, the problem line.
- `--radius-panel` (10px): `.next`, `.next-quiet`, `.float`.
- 4px: small tags and loading shapes.
- Round: stops, course dots, the count and the Now marker.
- Borders are 1px. The day line and its stops are 4px, and the mark for the current page is 3px.
- Icons are outlines on a 24 by 24 grid with a 2px stroke, round ends and no fill. Use `<svg class="icon" aria-hidden="true">`. They take the size and color of the text. Reuse the ones in `today.html`: today, calendar, question, plus, menu, alert.

## Components

### Buttons

Calm and flat. At least 2.5rem high, and 44px on phones.

| Class | Use it for | States |
|---|---|---|
| `.button` | Every normal action | Hover: the edge turns `--ink`. Pressed: `--rule` background |
| `.button .button-main` | The one main action of a view, such as Save | Hover: `--action-hover` |
| `.link-button` | A small action that looks like a link, such as "Not now" | Hover: a thicker underline |

Not available: use `disabled`. While saving: use `aria-disabled="true"`, change the words to "Saving...", and ignore clicks in the code, because the button still receives them. Use `a` to go somewhere and `button` to do something. Both can have the class `.button`. Put buttons side by side in `.actions`, which wraps.

**The One Main Action Rule.** A view has at most one `.button-main`. On Today the white button in the Next panel is the main action, so Today has none.

After "Done", the button becomes "Undo" in the same place, the row gets `.soft`, a `role="status"` line says "Marked done.", and the urgent tag is hidden.

### Tags

`.tag-urgent` is the only tag: an alert icon and capital words, such as "NOT HANDED IN", in `--urgent` with a 1.5px edge. It also works inside `.next`.

`.course` is a dot and the course's name: `<span class="course" data-course="teal">Chem</span>`.

### Inputs

`.fields` on the form puts 1rem between fields. `.field` holds a label and an `.input`, with 0.25rem between them. `.input` is for text, dates and selects. For an error, set `aria-invalid="true"` (the edge becomes 2px `--urgent`), and add a `.field-error` with the alert icon and words that say what to do. Connect it with `aria-describedby`. An input without a visible label needs an `aria-label`. `.quick-add` is the one-line form at the top of a page, and is hidden on phones, where the bar has Add.

### Navigation

`.shell` > `.shell-inner` > `.app-name` and `.nav`. Mark the current page with `aria-current="page"`: the text turns brighter and bolder and gets a 3px line. `.count` shows how many questions wait. Start every page with the skip link, `<a class="skip" href="#content">`.

On phones the same `.nav` becomes a fixed bar at the bottom, with an icon over each word: Today, Calendar, Needs you, Add, More. Items with `.desktop-only` leave the bar, and items with `.phone-only` appear only there. Every item in the bar needs an `.icon`. Check the bar at 320px when you add one.

The bar never has more than five items. In the end they are Today, Calendar, Study, Chat, More. When Study arrives (Section 5), it takes the place of Add, which becomes a "+" button in `.page-head` on phones. When Chat arrives (Section 8), it takes the place of Needs you, which moves under More with its `.count` on More.

`.page` leaves 6rem free below, so nothing hides behind the bar.

### Lists

`ul.rows` > `li.row`: words on the left, one button on the right, a thin rule below. The title is an `h3.row-what`, and the course and time are in `.row-facts`. Use this for every list of things.

### The Next panel

`.next` with `data-course` is the only filled panel in the app, and appears once on Today. It has a heading ("Next, in 25 min"), `.next-time`, `.next-what`, a line with the place, and one `.button`, which turns white by itself. When nothing is left, use `.next-quiet`: a plain panel that says so and what comes tomorrow.

### The day line

The signature part. `ol.line` with one `li` for each stop. In it: `time`, `span.stop` and `.line-body`, in that order.

- `data-course` on the `li` colors the line and the stop.
- `.line-over`: it has ended. Soft text, a filled stop, a grey line.
- `.line-now`: the current time, as a filled marker with the word "Now".
- `.line-free`: free time, only a `.line-body`, such as "Free for 2 h 45 min".
- A moved or added block says why: "Moved from ~~Mon 9:00 pm~~", with the old time in `<s>`.

### Questions

`.answers` > `.answer`: a button with the answer, and under it a `.quote` with where it comes from. Show the evidence for each answer. "Not now" is a `.link-button`.

### Messages, empty and loading

- `.problem`: old data or a lost connection. It stands above everything else, with an alert icon, what broke, how old the data is, and one way to fix it.
- Empty: one plain sentence, such as "Nothing is waiting for you." No picture.
- `.waiting`: a grey shape where content will come, without movement. Put it in an element with `role="status"` and an `aria-label`.

### Floating things

`.float` gives the surface, edge, padding and shadow. It sets no position. A form in it also gets `.fields`.

### Access and settings

- **Focus:** a 3px outline in `--action`, 2px away. In the bar it is `--on-shell`, and in `.next` it is white. Never remove it.
- **`hidden`:** the attribute works on every part, also on those with their own `display`. Use it instead of a new class.
- **High contrast mode:** the system replaces the colors and removes fills. What matters needs a border or words. `.next` has a transparent border for this, and course dots are drawn as borders. The bar has a fix that keeps transparent borders from marking every item as current.
- **Reduced motion:** the only motion is a color change of `--quick` (`160ms cubic-bezier(0.2, 0, 0, 1)`), and it turns off when the system asks for less motion.
- **Security policy:** it blocks `style="..."` in HTML, `<style>` blocks, and fonts or files from other sites. Use classes. React's `style` prop is allowed, because a script sets it. Keep it for values that must be calculated, such as a position in the calendar.

### Not designed yet

There is no look yet for these. Don't assume one exists:

- the calendar grid (week, month, semester)
- charts and tables for grades
- chat messages
- a neutral tag, for example for "maybe" or "AI-generated"
- the menu behind More, side panels and dialogs: only `.float` exists
- checkboxes, radio buttons, switches, tabs, and long text fields

To add a part:

1. Check that no part above fits.
2. Build it in `styles.css` with the existing variables. Add no new colors, sizes or fonts.
3. Show it in `states.html` with all its states and made-up data.
4. Look at it in light and dark at 1280, 390 and 320px, with the keyboard and in high contrast mode.
5. Add it here, and take it off the list above.

The color ramps in `.impeccable/design.json` are only for the design tool's own panel. Don't use them in the app.

## Do's and Don'ts

### Do:

- **Do** use the variables for every color, size, space and radius.
- **Do** set course colors with `data-course` and show the course's name.
- **Do** put lists in `.rows` with a 1px rule between items.
- **Do** say how old the data is, and where a date comes from.
- **Do** make every touch target 44px high on phones. Buttons, inputs and links inside `.actions` already are, so put a link that stands alone in `.actions`.
- **Do** write short, plain words with real times and numbers.

### Don't:

- **Don't** use gradients, glow or glass effects.
- **Don't** build stat tiles or a wall of cards.
- **Don't** put small decorative labels above headings.
- **Don't** use emoji as icons.
- **Don't** put a shadow on anything that isn't floating.
- **Don't** fill a second panel with a course color.
- **Don't** use `style="..."` in HTML.
- **Don't** show a guess as if it were certain, or make the student feel guilty.
