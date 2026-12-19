# Making the page look and read like a finished product

A brief for a multi-agent Claude Code session.

Written 2026-12-18 against commit `86859c7` on `main`. Statements about the code were checked against
that commit, and statements about the page against the running app in Chrome at 1024, 1440 and phone
widths, in both modes. Functions and ids are named instead of line numbers, since lines move.

The request, in the user's words: *"Any ideas how to customize the appearance (and appearance alone)
of this application to be more user friendly and visually appealing? I need a more human touch,
everything is still very LLM-ish in both language and appearance. I need a professional look."*

**How to read this.** The session that runs the work (the orchestrator) reads all of it. An agent given
one lane reads sections 3, 4 and 5, the part of 6 or 7 its lane covers, its lane in section 9, and the
gates in section 11.

Contents: the short version · 1 the goal · 2 what is wrong today · 3 how the page is built ·
4 rules · 5 traps · 6 the look · 7 the words · 8 decisions for the user · 9 the plan ·
10 running the agents · 11 gates · 12 on this machine · 13 set aside · 14 progress

---

## The short version

The chart artwork is good and is not touched. The page around it is what reads as machine-made. Five
causes, each with its fix:

| Today | Fix |
|---|---|
| Everything is monospace, 11 to 13 px, one weight, grey on black. | A proportional UI face on a real type scale, neutral light and dark themes that follow the system, and one accent used only for selection and focus. |
| The page is laid out in the order of the code. The chart, which is the product, starts 620 px down a desktop screen and 1,830 px down a phone. | Chart first. Tools on a bar that stays in view. Chart settings folded to one strip. The unit editor in headed sections. |
| Thirty buttons look alike. Remove looks like Add twin. | Groups, one primary action per group, a small icon set drawn in the app's own straight strokes. |
| The words are a private dialect: "Dress all under it alike", "Wear a picture", "Forget". | The verbs every other program uses. In-world terms (Folk, Throng, Wargear) stay, because they name things on the chart. |
| Help is 1,350 words in twelve unbroken paragraphs. | Short hints beside the fields that need them, and a help panel of headed lists. |

The work is CSS, HTML and text. No feature changes. No chart, link or file changes.

## 1. The goal

The page should look like a tool a small studio designed for people who draw order-of-battle charts,
and its words should read as if a person who uses software wrote them.

Done means:

- A first-time visitor sees the chart, and how to change it, on the first screen: at 1280 x 800 the
  chart starts within 160 px of the top, at 390 x 844 within 300 px.
- The page has a type scale, a spacing scale, a neutral palette in light and dark, and one accent.
  Every colour, size and space in the stylesheet comes from a token.
- Each group of controls has one obvious primary action. Selected, hover, focus, disabled and busy
  states each look different.
- Every label, button, tooltip, message and help line follows section 7. None of the words in its
  banned list appears in text a user can see.
- Everything the app did before, it does now, the same way: gate G3 proves it.
- Every chart drawn before draws byte for byte the same: gate G2 proves it.
- Keyboard, screen reader and high-contrast support are no worse: gate G6.
- The user has looked at before-and-after pictures at the end of each wave and said yes.

In scope: the stylesheet, the structure of `index.html`, every word a user can read on the page, the
favicon and the page's metadata. With the user's yes (section 8): a handful of presentation-only
changes in `src/main.rs`, the labels that also appear in a chart's key, and `README.md`.

Out of scope: what a chart looks like, any field or feature, the format of links and files, the
examples in `presets/`, the drawing code, and the voice of code comments.

## 2. What is wrong today

### 2.1 Appearance

Measured on the running page.

1. **One face, one size, one weight.** The whole page is `ui-monospace`. One element is 15 px bold
   (the title). Every other piece of text is 11, 12 or 13 px regular. Hierarchy comes only from
   brightness: `#e4e4e4` against `#8c8c8c`.
2. **Dark only, grey only.** `color-scheme: dark`, eight custom properties, no accent. On a system
   set to light the page is still black. The favicon's brass octagon is the only identity the app
   has, and it appears nowhere on the page.
3. **Every control is the same box.** A 1 px grey border, square corners. Primary, ordinary and
   destructive actions differ only by the white fill on the save buttons. Remove sits between Add
   twin and Move left and looks like both.
4. **The order of the code, not of use.** Top to bottom: header, 15 to 17 chart settings, 21 buttons
   in two rows, the chart, help, then the unit editor. At 1024 x 768 a new chart starts 627 px down.
   At 1440 x 900 with the Cadian example the chart starts 624 px down, the editor 1,733 px down, and
   the page is 4,435 px tall. At phone width the chart starts 1,831 px down, behind a 1,105 px
   settings form, and the page is 8,622 px tall. To edit a unit a user clicks it in the chart, then
   scrolls past the rest of the chart and the help to reach the form.
5. **Thirty buttons and download links.** The two rows over the chart hold 21. They wrap unevenly,
   and the right-aligned saves drop to a line of their own.
6. **Labels are sentences.** "Reinforced or reduced, besides units attached or detached". "Held by
   its own command: a formation's own, in no unit under it". "Key: the symbols used, and the
   strength of each formation". "Livery: the field divided, the part marked out in the second
   colour".
7. **Help is a wall.** One `<details>` holding about 1,350 words in 12 paragraphs, 12 px grey
   monospace, lines of about 100 characters.
8. **Small targets.** Buttons are 31 px tall, the Add and Forget buttons on kept tiles 19 px,
   checkboxes 15 px, `<summary>` rows 18 px. Tile captions are 11 px.
9. **Messages are browser dialogs.** Fourteen `alert()` and two `confirm()` calls in `main.rs`.
10. **Few states.** Nothing confirms a copy or a save. A PNG being painted only dims its button. A
    new chart is one blank frame on a white rectangle, with no hint of what to do next.
11. **Chrome and artwork are not told apart.** The preview and the drawing pad are light boxes on a
    black page; the chart's sheet has no edge of its own, so a dark look (Rune-stone, Forge, the
    dataslate) melts into the page.

### 2.2 Language

1. **A private vocabulary.** Units "wear" things, are "dressed", are "kept" and "forgotten"; marks
   are "cut"; a limit "takes hold"; things are "of its own", "afresh", "at the foot of the form".
   "Dress all under it alike." "Wear a picture." "Wear the path." "Each point is worn at once, where
   the choice above says." "Nothing brings it back."
2. **Explanations after a colon**, in labels, option lists and summaries: "Words: its own number,
   echelon, motto and lettering", "Drawing pad: cut a mark of your own".
3. **Long sentences that try to say everything**, joined by semicolons. The help has sentences of 60
   words and more.
4. **Several words for one thing.** mark, unit, symbol. look, dress, style. kept, saved. picked,
   chosen. "all under it", subordinates.
5. **Buttons named after a file format.** Open chart JSON, Save chart JSON, Add unit JSON.
6. **Messages that describe the machine.** "This browser has no room to keep the marks: they are
   kept until the page closes." "That picture is too large to wear, even shrunk: a simpler one
   fits."
7. The same voice runs through `README.md`, `CUSTOMIZE.md` and the code comments. Of those only the
   README is read by users.

### 2.3 What is already good, and stays

- The artwork, the 21 looks and the picture tiles the renderer draws for every picker.
- The address bar as the save file: no accounts, no server.
- Keyboard and screen-reader support: the chart is a radio group whose units are read out by
  description and level; dimmed buttons keep the keyboard's place; focus is always visible; pictures
  keep their colours in a forced-colours theme.
- One page with no dependency, no tracker and no third-party request.
- The swap of wording between the two modes (`data-g`).
- The in-world vocabulary, where it names things on a chart.

## 3. How the page is built

1. **One page.** `index.html` holds the markup and all the CSS (about 120 lines in one `<style>`).
   `src/main.rs` fills the pickers, draws the chart and the preview, and wires every control: Rust
   through `web-sys`, compiled to WebAssembly by Trunk. There is no JavaScript file, no framework
   and no CSS preprocessor.
2. **The address fragment is the save file,** and `<body onhashchange="location.reload()">` reloads
   the page whenever it changes. Switching mode, opening an example and opening a file all reload.
3. **The page redraws on every `input` event** of either form: the preview's SVG and the whole
   content of `#tree` are replaced at each keystroke.
4. **The two forms are the schema.** `<form id="look">` holds the chart's fields, `<form id="mark">`
   a unit's. A control with a `name` inside either is part of every chart, link and file.
5. **Tests read `index.html`** as text (`form` and `attr` in the tests of `src/presets.rs`), by
   plain string splitting.
6. **A push to `main` publishes the site** (`.github/workflows/pages.yml`: tests, Trunk build,
   GitHub Pages).

### 3.1 The hook contract

The Rust code finds these by id or selector and unwraps the result. The build has `panic = "abort"`,
so one missing hook is a blank page with no error on screen.

| Hook | Must stay |
|---|---|
| `#mark`, `#look` | `<form>` elements, written `<form id="mark"` and `<form id="look"` with the id first |
| `.modes [data-mode=""]`, `.modes [data-mode="40k"]` | both present; the current one gets `aria-current="page"` |
| `[name=mode]` inside `#look` | the hidden input |
| `#folk`, `#icon`, `#livery` | picker hosts, `class="tiles"` spelt exactly so, with no second class |
| every `<select name=...>` | one per pick-one field that has no tile host |
| `#tree` inside `.sheet` | `.sheet` is the element that scrolls |
| `#preview`, `#checks`, `#examples`, `#colours`, `#kept-units` | filled by the page |
| `#wide`, `#tall` | `<input>` elements, no `name` |
| `#add`, `#sibling`, `#twin`, `#cut`, `#left`, `#right`, `#undo`, `#redo` | clickable; get `aria-disabled` |
| `#copy-look`, `#paste-look`, `#dress-under`, `#clear-look`, `#keep-unit` | clickable; two of them get `aria-disabled` |
| `#open`, `#add-json`, `#kept-open` | clickable; each opens `#file` |
| `#file`, `#own-pad-file` | `<input type="file" hidden>` |
| `#svg`, `#chart-svg`, `#chart-json`, `#unit-json`, `#kept-json`, `#reset` | `<a>` elements: the page sets `href` and `download` on them |
| `#png`, `#chart-png` | buttons; `aria-disabled="true"` while a PNG is painted |
| `#own-pad-to` | `<select>` with the values `emblem`, `badge`, `crestown` |
| `#own-pad-grid`, `#own-pad-marks`, `#own-pad-paste` | the pad, its kept drawings, its `<textarea>` |
| `#own-pad-undo`, `#own-pad-clear`, `#own-pad-picture`, `#own-pad-trace`, `#own-pad-keep`, `#own-pad-import` | clickable, each with `form="own-pad"` |
| `[data-g]` | see 3.5 |
| `html` | the page sets `class="grim"` on it in the 40k mode |

Every other class (`export`, `saves`, `save`, `kept`, `hint`, `grid`, `checks`, `wide`, `examples`,
`none`, `pad-paste`, `custom`, `charge`, `livery`, `crestown`, `grim-only`) is used only by the
stylesheet and may be renamed with it. The ids `chart`, `own-colours`, `own-words`, `own-heraldry`
and `own-pad` are used by the stylesheet and by `form="own-pad"`.

### 3.2 Markup the Rust code writes

A stylesheet has to reach these without a class of its choosing.

| Into | What |
|---|---|
| each `<select>` | `<option value="id">Label</option>` |
| `#folk`, `#icon`, `#livery` | `<label><input type="radio" name value><svg aria-hidden="true">…</svg><span>Label</span></label>`. In the fantasy mode `#icon` groups them: `<details name="icon-group" open><summary>Heading</summary><div class="tiles">…</div></details>`, nine groups, one open at a time |
| `#tree` | one `<label style="left;top;width;height">` per unit (percentages), each holding `<input type="radio" name="unit" aria-label="…, level n">`, then one `<svg aria-hidden="true">`. `#tree` itself gets `style="--half:…px;--ratio:…;background:#…"` |
| `#preview` | one `<svg>`, and `style="background:#…"` |
| `.sheet` | `style="--wide:…px;--tall:…px;"`, or an empty style |
| `#checks` | nothing, or `<p>heading</p><ul><li>…</li></ul>` |
| `#examples` | after its own text, one `<span><a href="#chart=…">Name</a> <a href="data:…" download aria-label="JSON file of Name">JSON</a></span>` per example |
| `#kept-units` | per kept unit `<span><svg style="background:#…">…</svg><span>Name</span><span><button data-add>Add</button><button data-forget>Forget</button></span></span>` |
| `#own-pad-marks` | the same without the name, the buttons carrying `form="own-pad"` |
| `#own-pad-grid` | one `<svg viewBox="-4 -4 80 56">`: grey dots `#8c8c8c`, ink `#141414`, a red marker `#b3261e`, all fixed |
| `#colours` | `<option value="#rrggbb">` swatches for every colour well |
| buttons | `aria-disabled="true"` or `"false"` |
| download links | no `href` until their file is ready |

### 3.3 CSS that is behaviour

These rules do work that would otherwise be code. Restyle around them; keep what they do.

- `form:not(:has(select[name=fill] option[value=custom]:checked)) .custom { display: none }` and its
  three siblings for `.charge`, `.livery` and `.crestown`: a colour well or a field shows only while
  the choice that uses it is made.
- `html:not(.grim) .grim-only { display: none }`.
- `.kept:empty` and `#checks:empty` hide.
- `#tree` and `.sheet` sizing: `--half`, `--ratio`, `--wide`, `--tall`, `min-width: calc(var(--half) / 2)`,
  `overflow: auto`, and `scrollbar-gutter: stable` under a Max height (a Firefox difference).
- `#tree svg { pointer-events: none }`, `#tree label { position: absolute }`, and
  `.tiles input, #tree input { position: absolute; opacity: 0; inset: 0 }`: the radio lies over its
  whole tile or unit, and the chart's picture lets clicks through.
- `forced-color-adjust: none` on `#preview`, `.sheet`, tile labels, the pad and kept pictures.
- `[aria-disabled=true]` is dimmed but still focusable; `.save[aria-disabled=true]` shows a busy
  cursor; `a:not([href])` is dimmed until its file is ready.
- On phones: the sticky preview, `scroll-padding-top`, and the rule that hides the aside's hint.

### 3.4 Where the words live

| Tier | Where | Reaches a chart? |
|---|---|---|
| 1 | Text, `title`, `aria-label`, `placeholder` and `data-g` in `index.html`; the `<title>` and the meta description | no |
| 1 | String literals in `src/main.rs` (alerts, confirms, the Add and Forget buttons, their aria-labels, the heading over the checks, the "JSON" link, the 40k `<title>`) and the error sentences in `src/own.rs` | no |
| 1 | Tables only the page lists: the looks' names (`LOOKS` in `symbol.rs`, `STYLES` in `imperial.rs`), `LETTERINGS`, `LINES`, `BORDERS`, `SEALS`, `FRAMINGS`, `DISPLAYS`, `FILLS`, `CHARGES`, and the headings of the unit-type groups (`ICON_GROUPS`) | no (prove it with G2) |
| 2 | Tables a key may draw and file names are built from: folk and services, unit types, the marks above and below, sizes, standings, statuses, `RELATIONS`, `ADJUST`, `LIVERIES`, `RIMS`, `HATCHES`, crests, `Kit.marks`, `Kit.heads`, `READS`, `OWN`, `READING`, `ORGANIC`, "Key", "Strength" | yes: the key drawn in every exported chart, the names of saved files, and what a screen reader hears |
| 2 | The sentences of `symbol::checks`, listed under the chart | no, but tests assert them word for word (`strength_adds_up_and_is_checked`, `checks_know_its_own`) |
| 3 | `README.md` | no |

Tier 1 is this job. Tiers 2 and 3 are decision D3. A tier 2 label is drawn by the pen, which has
only these letters: `A-Z 0-9 . , - + / ( ) ' : ! ? & " ; # % * =` and `±`.

### 3.5 The two modes

In the 40k mode `Page::open` sets `class="grim"` on `<html>` and walks every `[data-g]` element: if
the element has a `placeholder`, the placeholder becomes the `data-g` text; otherwise its whole text
content does. So a `data-g` element is a text-only element or an input. Every wording that differs
between the modes has a pair to keep in step: the element's own text for fantasy, `data-g` for 40k.
A `title` attribute cannot differ between the modes.

## 4. Rules

For every agent and every change.

1. **Appearance alone.** After the work, the same clicks and keystrokes give the same chart, the
   same files and the same link as before. If a change needs a new handler, a new stored value or a
   new field, it is not in this job.
2. **Charts are untouched.** No change under `src/` alters a drawing. Gate G2.
3. **The hook contract holds** (3.1), and so does the behaviour of the rules in 3.3.
4. **The laziest tool that works.** CSS before markup, markup before Rust strings. Rust logic
   changes only in lane R, and only with the user's yes (D4).
5. **Nothing new to depend on.** No framework, no CSS library, no utility classes, no icon font, no
   JavaScript file, no CDN, no web request the page does not make today. A web font, if the chosen
   direction has one, is one open-licensed family, self-hosted.
6. **One hand.** Colours, type sizes, spaces, radii, shadows and durations are tokens, defined once.
   Outside the token block the stylesheet has no colour literal and no font size in px. A lane that
   needs a value the tokens lack asks the orchestrator for a token.
7. **Both modes, both themes, 360 to 2560 px wide.** A change is not done until it is right in all
   of them.
8. **Access does not go down.** Visible focus everywhere. Body text at 4.5 to 1, control edges at
   3 to 1. Targets at least 24 x 24 px, 44 px tall on a coarse pointer. Tab order follows reading
   order. `prefers-reduced-motion` and forced colours are respected. Dimmed buttons keep the
   keyboard's place. No ARIA role that promises keyboard behaviour the page does not have (`menu`,
   `toolbar`, `tablist`, `dialog`).
9. **No cost per keystroke.** No `filter`, `backdrop-filter` or large blurred shadow on anything
   that holds the chart. Typing a name in the Cinder Wardens example feels as quick as before.
10. **The words follow section 7.** It replaces rule 12 of `CUSTOMIZE.md` ("in the voice already
    there") for everything a user reads. In-world terms stay. British spelling, as now. Code
    comments keep their voice and are not rewritten; a new comment is plain.
11. **Do not edit** `presets/`, `src/typefaces.rs` (a program writes it), `src/art.rs`,
    `src/imperial.rs` beyond a tier 1 label, or anything in `fonts/` and `misc/`.
12. **Never run `cargo fmt`.** Long lines are the style here. Formatting rewrites every file.
13. **Git.** Stage files by name, never `git add -A` or `commit -a`. Never push: a push to `main`
    publishes. Leave the user's uncommitted change to `.gitignore` alone. Commit messages read
    "Area: what changed", in plain words.
14. The other house rules of `CUSTOMIZE.md` section 4 still hold where Rust is touched: all input
    is hostile, no panic on a user's data, nothing grows per redraw.

## 5. Traps

Not obvious from the code, and costly when met unprepared.

- **T1. The fragment is the chart.** A link such as `href="#help"` replaces the chart with nothing
  and reloads the page. No fragment links, no `:target`, no skip link by fragment, anywhere. Menus
  and panels use `<details>` or the `popover` attribute.
- **T2. A missing id is a dead page** (3.1). Foundation step F4 turns this into a failed test.
- **T3. Tests parse `index.html` by splitting strings.** Inside the two forms: attributes in double
  quotes with one space before each; no `<`, `>` or `"` inside an attribute value; `<form id="mark"`
  and `<form id="look"` exactly; a text field keeps `maxlength`, a number field `min` and `max`; a
  picker host keeps `class="tiles"` with no second class; a ticked-by-default box keeps `checked`.
- **T4. No new form controls inside `#look` or `#mark`.** A named one becomes a field of every
  chart. A nameless checkbox written with `checked` writes `"": false` into every saved file
  (`boxes` and `object` in `main.rs`). A `<button>` without `type="button"` submits the form and
  reloads the page, and once a form has a submit button, Enter in any field submits it. A named
  `<fieldset>` or `<output>` lands in `form.elements`. View state (a panel open or shut, a tab) is a
  `<details>` or lives outside the forms. A `<details name="…">` is safe if its name has a hyphen,
  which no field has.
- **T5. A field is its name, its place and its attributes.** Do not rename a control, move it from
  one form to the other, take it out of its form's tags (not even with `form=`), or change its
  `value`, default, `maxlength`, `min`, `max`, `step`, `inputmode` or option values. The order of
  fields inside a form may change. `<select name="stack">` has options with no `value`: their text
  is their value, so "1" to "4" stay as they are.
- **T6. A picker's first tile is every unit's default,** and the page ticks it only when the host
  starts empty. Put nothing inside `#folk`. Leave the None tiles of `#icon` and `#livery` first and
  alone. In a `<select>`, the first option written in `index.html` is the default.
- **T7. `data-g` replaces the whole text of its element** in the 40k mode. An icon or a `<small>`
  placed inside such an element vanishes there. Put it beside the element.
- **T8. The page overwrites attributes.** `class` on `<html>` (so a class of yours there is lost in
  40k: use `<body>` or a data attribute), and `style` on `#preview`, `#tree` and `.sheet` (so an
  inline style there is lost at the first draw).
- **T9. Links are links and buttons are buttons.** The five download controls and `#reset` are
  `<a>` because the page sets `href` on them. Restyle them as buttons; do not turn them into
  `<button>`.
- **T10. The sheet's arithmetic.** The chart is drawn at half size where there is room and never
  under a quarter. `.sheet` is `fit-content` wide, at most the window less 40 px of gutter, with
  16 px of padding each side; `Page::show` scrolls `.sheet`, and nothing else, to bring the picked
  unit into view. The examples test (`ROOM` in `src/presets.rs`) allows a chart 4,512 units wide,
  which is 1,128 px at a quarter. A 1,220 px window leaves 1,131 px after a 17 px scrollbar, 40 px
  of gutter and 32 px of padding, so the widest examples fit with 3 px to spare. Keep that sum. If
  gutters or padding grow, or a panel sits beside the chart, the widest examples scroll sideways in
  a window that showed them whole. The user asked on 2026-12-17 for the chart to have the whole
  window; do not take width back from it without asking (D2).
- **T11. The pad draws in fixed dark ink,** so its ground stays light in both themes. The preview
  and the chart take their paper from the look, inline: 21 papers, from white to near-black, all
  have to sit well on the page in both themes.
- **T12. `autocomplete="off"` stays on both forms.** The page reloads often, and a browser that
  restores form values after a reload would put stale ones over the link's.
- **T13. `clip-path` clips outlines and shadows.** A chamfered button needs its focus ring inside
  (an inset shadow) or on a wrapper.
- **T14. Sticky bars hide what they cover.** Set `scroll-padding-top` on `<html>` to their height so
  a focused control is never under one. `position: sticky` stops working inside an ancestor with
  `overflow` set, so `#chart` gets none.
- **T15. `:has()` is re-evaluated as the page redraws.** Keep each `:has()` anchored to a small
  subtree, as the four rules in 3.3 are anchored to `form`.
- **T16. A reload forgets everything that is not in the link:** which panels are open, the scroll
  inside the sheet. The page has to be right in its resting state, with every `<details>` as
  `index.html` writes it.
- **T17. Trunk copies only what it is told to.** A new file reaches `dist/` through a
  `<link data-trunk rel="…">` in `index.html`: `rel="inline"` puts a CSS or SVG file into the page
  at build time, `rel="copy-file"` and `rel="copy-dir"` copy under the same names, `rel="css"`
  copies with a hashed name. The site is served from a subfolder with `--public-url ./`, so every
  URL is relative, with no leading slash. A folder of web fonts must not be called `fonts/`: this
  machine's `.gitignore` hides that folder, and the three files in it are free for personal use
  only and must never be committed.
- **T18. A worktree has only what git tracks.** No `.claude/launch.json`, no `fonts/`, a cold
  `target/`, and not this file until it is committed (F2).
- **T19. The browser remembers.** Kept units, kept drawings and pictures live in `localStorage`
  under `order-of-battle-units`, `order-of-battle-marks` and `order-of-battle-picture-…`. Take
  screenshots and run checks in a throwaway profile, and seed what a picture needs to show.
- **T20. `alert()` and `confirm()` stop a scripted browser.** Replace both before the page loads,
  record what they were given, and answer yes.
- **T21. One class, four jobs.** `.export` styles the chart's two button rows, the preview's row
  and the pad's two rows. `.hint` styles the help, the checks and two notes. Split them by role
  before styling them.
- **T22. The page can be slow to compile and quick to break silently.** After any change to
  `index.html`, load the page in both modes and read the console. A blank page with nothing in the
  console is T2.

## 6. The look

### 6.1 Principles

1. **The chart is the product; the page is its frame.** Chrome is neutral and quiet, like the grey
   surround of a drawing program, so that every one of the 21 papers looks right on it.
2. **The only colours on screen are the chart's, plus one.** Blue, red, green and yellow mean
   friend, foe, neutral and unknown on a chart, so the page's accent is none of them.
3. **Chart first.** Whatever is not needed to read or change the chart is one click away.
4. **Hierarchy from type and space, not from boxes.** Fewer borders. Groups are made by distance
   and a heading.
5. **The app's own hand, used twice or three times.** The artwork is cut in straight strokes with
   chamfered corners. The chrome borrows that for the logo, the icons and the primary button, and
   nowhere else.
6. **Nothing moves unless the user moved it.**

### 6.2 Direction A, "Light table" (recommended)

A neutral grey desk with the chart lying on it as a sheet of paper. Monochrome chrome: the primary
button is ink, not a colour. One accent, a guide magenta, the colour drafting and print programs use
for guides because no artwork contains it. It marks the selected unit, the selected tile, the
current mode and keyboard focus. System UI type, so the page feels native and loads nothing.

Starting tokens. The contrast figures are WCAG 2 ratios, computed on 2026-12-18; G6 computes them
again from the built page. In the dark theme every pair below passes too (`--ink-3` 4.7 to 1 on
`--surface`, `--edge` 3.3, `--signal` 5.7). On the desk, text is `--ink` or `--ink-2`: `--ink-3`
and `--edge` are too faint there in the light theme, so no hint and no control sits straight on it.

```css
:root {
  color-scheme: light dark;
  --desk:    #e4e5e7;   /* behind the sheet */
  --surface: #f6f6f7;   /* bars, panels, the page */
  --field:   #ffffff;   /* inputs */
  --ink:     #1b1d21;   /* text, the primary button: 15.6 to 1 on --surface */
  --ink-2:   #555a63;   /* labels: 6.4 to 1 */
  --ink-3:   #696e78;   /* placeholders, hints, captions: 4.7 to 1 on --surface, 5.1 on --field */
  --rule:    #d3d5d9;   /* dividers */
  --edge:    #878c96;   /* control borders: 3.4 to 1 on --field, 3.1 on --surface */
  --signal:  #b5146b;   /* selection and focus, nothing else: 6.4 to 1 on white, 5.1 on --desk */
  --warn-ink: #7a4d00;  --warn-bg: #fff4d6;   /* the checks; semantic, not the accent */
  --paper:   #e8e8e5;   /* the pad's ground, the same in both themes (T11) */

  --font: system-ui, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
  --mono: ui-monospace, "Cascadia Mono", Consolas, Menlo, monospace;   /* path fields and <kbd> only */
  --t-1: .75rem;  --t-2: .8125rem;  --t-3: .875rem;  --t-4: 1rem;  --t-5: 1.25rem;   /* 12 13 14 16 20 */
  --s-1: 4px;  --s-2: 8px;  --s-3: 12px;  --s-4: 16px;  --s-5: 24px;  --s-6: 32px;  --s-7: 48px;
  --h: 32px;      /* a control's height; 44px under (pointer: coarse) */
  --r: 2px;       /* corners; the chamfer is --cut */
  --cut: 6px;
  --shadow: 0 1px 2px rgb(0 0 0 / .08), 0 8px 24px rgb(0 0 0 / .10);   /* the sheet and popovers */
  --ease: 120ms ease-out;   /* colour and opacity only */
}
@media (prefers-color-scheme: dark) {
  :root {
    --desk: #17181a;  --surface: #1f2023;  --field: #121315;
    --ink: #e8e9ec;  --ink-2: #a9adb6;  --ink-3: #858a94;
    --rule: #2e3034;  --edge: #6b707a;  --signal: #f06ba8;
    --warn-ink: #ffd27a;  --warn-bg: #3a2c08;
  }
}
```

Type: 14 px body and controls, 13 px labels and hints, 12 px captions and nothing smaller, 16 px
section headings, 20 px page title. Two weights, 400 and 600. `font-variant-numeric: tabular-nums`
on numeric fields. Running text at most 65 characters wide.

### 6.3 Direction B, "Drafting office" (the alternative to show beside A)

Cool blue-grey surfaces. The desk carries a faint 16 px dot grid, the one the drawing pad already
has. Hairline rules instead of filled panels. Labels and headings in a condensed DIN-style face,
the lettering of technical drawings (Barlow Semi Condensed at 500 and 600, self-hosted; check that
its licence file says SIL Open Font License before committing it). Body text stays system UI. The
accent is safety orange, `#c2410c` on light and `#ff8a3d` on dark. Sharper and more technical than
A, at the cost of one font file.

Both directions share everything in 6.4 to 6.8.

### 6.4 Components

- **App bar.** 48 px, sticks to the top, `--surface` with a bottom rule. Left: the logo and the
  wordmark (6.6). Then the mode switch, a segmented control: two links in one box, the current one
  filled with `--ink`. Then Examples, a menu. Right: Open, Save chart, Export SVG, Export PNG, New
  chart, Help.
- **Toolbar.** 40 px, sticks under the app bar. Groups divided by a 16 px gap and a rule:
  structure (Add subordinate, Add sibling, Duplicate, Move left, Move right, Delete), history
  (Undo, Redo), style (Copy style, Paste style, Apply to subordinates, Reset style), library.
  On a phone it scrolls sideways in one row; it does not wrap.
- **Buttons.** Three kinds. Primary: filled `--ink`, text `--surface`, chamfered by `--cut`; one
  per group (Save chart; Add subordinate). Default: 1 px `--edge`, transparent. Quiet: no border
  until hover; for toolbar items and the buttons on library cards. All `--h` tall, 12 px side
  padding, 14 px, weight 600 on primary only. Delete is a default button at the end of its group
  after a gap, not a red one. Dimmed (`[aria-disabled=true]`, `a:not([href])`): `--ink-3` text, no
  hover. Busy (`.save[aria-disabled=true]`): the same with a progress cursor.
- **Fields.** Label above, 13 px, `--ink-2`. Control `--h` tall, `--field` ground, 1 px `--edge`,
  `--r` corners. Focus: a 2 px `--signal` outline, 1 px off. Hint below, 12 or 13 px, `--ink-3`.
  Grid of `minmax(220px, 1fr)` columns, 16 px between columns, 12 px between rows. Native
  `<select>` elements stay native; style the box, not the list. Path fields (`emblem`, `badge`,
  `crestown`, the paste box) in `--mono`.
- **Tick boxes.** 16 px, `accent-color: var(--ink)`, the whole row clickable and `--h` tall.
- **Tiles.** Caption 12 px, `--ink-2`. Hover: `--surface` ground. Selected: a 2 px `--signal`
  outline drawn inside, caption `--ink` at 600. Focus keeps its own ring. Captions wrap, never
  clip; tiles in a row align at the top.
- **Disclosure rows** (`<summary>`). Full width, 36 px, weight 600, a chevron that turns when
  open, a rule below. The whole row is the target.
- **The sheet.** A full-width band in `--desk`. The chart (`#tree`) gets a 1 px `--rule` outline
  and `--shadow`, so a dark paper still has an edge on a dark desk. 24 px around it if T10's sum
  still holds, else 16.
- **A unit in the chart.** Hover: a 1 px dashed `--signal` outline. Selected: a 2 px solid
  `--signal` outline and a faint veil. Keyboard focus: keep today's ring of white over black, which
  reads on every paper.
- **Library cards** (`.kept > span`). 1 px `--rule`, the picture on its own paper, the name at
  12 px, two quiet buttons at least 28 px tall.
- **The checks.** A panel with a 3 px `--warn-ink` stripe on the left, `--warn-bg` ground, the
  heading at 600, the list at 14 px.
- **Help.** A panel at most 65 characters wide: 16 px headings, short lists, `<kbd>` for keys.
- **Menus and panels.** `<details>` for a menu that belongs to its button (Examples, Export, More
  settings). The `popover` attribute with a `popovertarget` button for a panel that floats (Help),
  which needs no script. Check current browser support before relying on anything newer than
  those, and make sure the page still works where it is missing.
- **Loading and empty.** Until the page has drawn, `#tree:empty::before` says "Loading…". While
  the chart has one unit (`#chart:not(:has(#tree label + label))`), a one-line hint sits beside
  it: "Select the unit to edit it, or open an example." Both are CSS; no code.

### 6.5 Layout

Order, top to bottom: app bar, toolbar, chart settings strip, the desk with the chart, the checks,
the unit editor, the footer.

```
┌──────────────────────────────────────────────────────────────────────────────────────────┐
│ ▣ ORDER OF BATTLE   Fantasy │ Warhammer 40,000   Examples ▾      Open  Save chart  Export ▾  Help │  sticky
├──────────────────────────────────────────────────────────────────────────────────────────┤
│ + Subordinate  + Sibling  Duplicate  ◂  ▸  Delete │ Undo  Redo │ Copy style …  │ Library ▾ │  sticky
├──────────────────────────────────────────────────────────────────────────────────────────┤
│ Theme [            ▾]   Title [              ]   More settings ▸        Max width [ ] height [ ] │
├──────────────────────────────────────────────────────────────────────────────────────────┤
│                               the desk, the whole window wide                            │
│                         ┌────────────────────────────────────┐                           │
│                         │           the chart sheet          │                           │
│                         └────────────────────────────────────┘                           │
│ ▌ Check these: …                                                                         │
├───────────────────────┬──────────────────────────────────────────────────────────────────┤
│ preview (sticky)      │ Symbol · Organisation · Labels · Held by command · Colour ·       │
│ Symbol SVG   PNG      │ Customise · Export                                               │
└───────────────────────┴──────────────────────────────────────────────────────────────────┘
```

- **Chart settings.** All of it stays one `<form id="look">`. Theme and Title are always in view.
  The other fields sit in a `<details>` inside the form, closed. Max width and Max height have no
  `name` and belong to the screen, so they may leave the form and sit at the end of the strip.
- **The unit editor.** One `<form id="mark">`, in headed sections, fields in this order:
  Symbol (`folk`, `icon`, `standing`, `size`, `mod1`, `mod2`, `inscription`, `stack`, `status`,
  `command`, `warband`, `feint`); Organisation (`relation`, `adjust`); Labels (`name`, `throng`,
  `commander`, `wargear`, `notes`, `location`, `sighted`, `count`, `direction`, `labels`); Held by
  its command (`hqcount`, `hqkit`); Colour (`fill`, `colour`); Customise (the four `<details>` as
  they are); Export (`scale`).
- **Library.** Keep this unit, the kept tiles and the four file buttons move into one menu or
  panel, so the toolbar loses five buttons.
- **Breakpoints.** Under 760 px: one column, the toolbar scrolls sideways, the settings strip is
  one closed row, the small sticky preview stays. 760 px and up: as drawn. Decision D2 offers a
  third arrangement from 1,640 px: the editor docked to the right of the chart in a 420 px column
  with its own scroll. 1,640 less 420 is 1,220, so the chart keeps exactly the room T10 counts on;
  a narrower breakpoint or a wider column breaks that sum.
- The tagline does not fit a 48 px bar. Keep it as the meta description and as the first line of
  Help.

### 6.6 Identity

- **Logo.** The favicon's chamfered frame, as an inline SVG in the app bar, 24 px.
- **Wordmark.** "Order of Battle" in the mode's own lettering: carved Dwarf capitals in the
  fantasy mode, blackletter in the 40k mode. No font file is needed: type the words into the
  chart's Title field, save the chart as SVG, and lift the title's paths. The `<h1>` keeps its
  text for screen readers and search; the SVG is `aria-hidden`. Show one mode's with `.grim-only`
  and the other's with its opposite. The charts already draw with these letterings and the footer
  credits them; using them for the site's own name is more prominent, so ask the user (D1).
- **Icons.** One set of about 24, drawn for this app: a 20 x 20 grid, straight strokes only
  (`M`, `L`, `Z`), 1.5 px, mitred joins, `currentColor`, chamfers where another set would have
  curves. Undo and Redo are bent arrows of three strokes. They live in one `icons.svg` of
  `<symbol>` elements, inlined at build (T17), and are used as
  `<svg class="icon" aria-hidden="true"><use href="#i-…"/></svg>` beside a text label. Ids, fixed
  so that lanes agree: `i-add-sub`, `i-add-sibling`, `i-duplicate`, `i-delete`, `i-left`,
  `i-right`, `i-undo`, `i-redo`, `i-copy-style`, `i-paste-style`, `i-apply-down`, `i-reset-style`,
  `i-library`, `i-open`, `i-save`, `i-export`, `i-new`, `i-help`, `i-image`, `i-trace`,
  `i-download`, `i-chevron`, `i-warning`, `i-close`. Toolbar buttons keep their words from
  1,200 px up; below that the structure and history groups may show icons alone, each with an
  `aria-label` and a `title`.
- **A tint for each mode.** `html.grim` already tells the modes apart, so a token or two may
  differ there. Keep it to the wordmark and one token.
- **Metadata.** `<meta name="theme-color">` for each theme. Charts are shared as links, so an
  Open Graph title, description and picture make a pasted link look cared for; the picture needs
  an absolute URL, which ties the page to its address, so that is asked (D1).

### 6.7 States, motion, themes

- Every interactive thing has hover, focus-visible, pressed, selected where it applies, and
  dimmed. They differ by more than colour.
- Motion: colour and opacity over `--ease`, and the chevron's turn. Nothing else. All of it off
  under `prefers-reduced-motion`.
- Themes follow the system through the media query above. No switch on the page: a switch needs a
  stored value and code to apply it before the first paint at every reload.
- Scrollbars take `scrollbar-color` from the tokens. `::selection` uses a tint of `--signal`.
- In a forced-colours theme the pictures keep their colours and every control still has an edge.

### 6.8 Do not introduce

The looks that mark a page as machine-made as surely as monospace-on-black does.

- Inter, Geist or Space Grotesk as the face. Any face chosen because it is the usual one.
- A purple or blue gradient, gradient text, a glow, frosted glass.
- Emoji or sparkles as icons or section markers.
- Every group in the same rounded card with a border and a shadow.
- Pills. Corners rounder than 4 px.
- Small capitals with wide tracking over every section.
- A centred hero with a tagline and two buttons.
- Near-black with one neon accent used as decoration. Warm cream with a serif and terracotta.
- An icon beside every label. Cards that lift or grow on hover.
- A hand copy of a popular component kit: its greys, its focus ring, its icon set.
- Toasts for everything. A shimmer for something that loads at once.

## 7. The words

### 7.1 Voice

1. Use the word other software uses: select, delete, duplicate, save, export, import, apply, reset,
   library, style, theme.
2. A button is a verb, or a verb and its object. A label is a noun, three words at most where it
   can be. Sentence case. No full stop on labels and buttons.
3. A label does not explain itself after a colon. What a field needs said goes in a hint under it,
   twelve words at most.
4. Speak to the person: "you", and contractions where they are natural.
5. Things do not have intentions. A unit does not wear, hold, stand, keep or forget. A browser
   does not refuse. Say what the person can do.
6. One sentence, one idea. No semicolons. No "not X but Y". No aside between dashes.
7. Limits are plain: "Up to 8 letters."
8. A message says what happened and what to do next.
9. In-world terms stay where they name what is on a chart: Folk, Standing, Throng, Wargear, Head
   count, Kin and oath-allies in the fantasy mode; Service, Affiliation, Echelon, Designation in
   40k. Interface words are the same in both modes.
10. British spelling: colour, customise, organisation.

Not to appear in anything a user reads (markup text and string literals; code comments and names
are not searched): wear, wears, worn, dress, dressed, kept, forget, forgotten, afresh, "cut" for
draw, "picked" for selected, "of its own", "of your own", "takes hold", "at the foot of", "stands
to", "holds" for contains, "at most" where "up to" fits.

### 7.2 Glossary

One word for each thing, everywhere on the page.

| Thing | Word | Not |
|---|---|---|
| A node of the chart | unit | |
| The drawing of one unit | symbol | mark |
| The small signs above and below the icon | modifier, or "above the icon" and "below the icon" | mark above, mark below |
| The chart-wide look (`style`) | theme | look |
| One unit's colours, rim, hatching, lettering and badge | style | look, dress |
| The unit being edited | selected unit | picked unit |
| A unit directly under another | subordinate | "all under it" stays as "and its subordinates" |
| Units and drawings stored in the browser | library; save to, delete from | kept, keep, forget |
| A drawn icon, badge or crest | drawing; "custom icon", "badge", "crest" by where it is used | device, mark |
| A PNG, JPEG or WebP | image | picture |
| The chart as a `.json` file | chart file; unit file; library file | chart JSON |
| SVG and PNG output | export | save |
| The list under the chart | checks, each one an issue | "what does not add up" |

### 7.3 Rewrites

Proposals. Lane C may better them within 7.1 and 7.2. Where two wordings are given, the first is
the fantasy mode's and the second goes in `data-g`.

| Where | Today | Proposed |
|---|---|---|
| Mode links | Fantasy: Dwarf-cut · Warhammer 40,000: Imperial Guard | Fantasy · Warhammer 40,000 |
| Tagline | Unit marks cut the Dwarf way: straight strokes only, for kin, Manlings, Elves, Orcs, Goblins and twenty more folk. | Draw order-of-battle charts for fantasy armies, in a hand-cut Dwarf style. / Draw order-of-battle charts for the Imperial Guard and Space Marines, in NATO or Imperial styles. |
| Example's file link | JSON | Download (an icon with that label) |
| `#look` aria-label | Look of the chart | Chart settings |
| `style` | Look | Theme |
| `frames` | Frames | Frame shapes |
| `lines` | Lines | Connecting lines |
| `crestown` | Crest of your own; "cut it on the pad, or a path" | Custom crest; "Draw it below, or paste a path" |
| `display`, first option | Situation: movement, locations and times | Full situation |
| `marking` | Marking, head and foot / Classification marking | Header and footer marking / Classification marking |
| `footer` | Motto under the chart | Motto |
| `sizenames` | Names of the sizes of unit / Names of the echelons | Size names / Echelon names |
| `legend` | Key: the symbols used, and the strength of each formation | Show the key |
| `wrap` | Long labels on two lines | Wrap long labels |
| `#wide`, `#tall` | Max width on the page, px; "no limit" | Max width (px); "None" |
| `#twin` | Add twin | Duplicate |
| `#cut` | Remove | Delete |
| `#open` | Open chart JSON | Open… |
| `#chart-json` | Save chart JSON | Save chart |
| `#chart-svg`, `#chart-png` | Save chart SVG, Save chart PNG | Export SVG, Export PNG |
| `#copy-look`, `#paste-look` | Copy look, Paste look | Copy style, Paste style |
| `#dress-under` | Dress all under it alike | Apply to subordinates |
| `#clear-look` | Clear look | Reset style |
| `#keep-unit` | Keep this unit | Save to library |
| `#add-json` | Add unit JSON | Insert unit file… |
| `#unit-json` | Save unit JSON | Save unit as file |
| `#kept-open`, `#kept-json` | Open kept units, Save kept units | Import library…, Export library |
| Kept tiles (`main.rs`) | Add, Forget | Add, Delete |
| Heading over the checks (`main.rs`) | What does not add up, as the fields state it: | Check these: |
| Help | How the chart works | Help |
| `#svg`, `#png` | Save SVG, Save PNG | Symbol SVG, Symbol PNG |
| `#reset` | Reset | New chart |
| Note under the preview | The address bar always holds this exact mark, and the whole chart with it: bookmark it or share it to keep it. Reset starts both afresh. | Your chart is saved in the page address as you work. Bookmark or share the link to keep it. |
| `mod1` | Arms (mark above) / Equipment (mark above) | Arms, above the icon / Equipment, above the icon |
| `mod2` | Quality (mark below) / Quality or mobility (mark below) | Quality, below the icon / Mobility or quality, below the icon |
| `size` | Size of unit / Echelon | Size / Echelon |
| `relation` | Relation to the unit above | Relationship to the unit above |
| `adjust` | Reinforced or reduced, besides units attached or detached | Reinforced or reduced. Hint: Adds to what attached and detached units already show. |
| `stack` | Stack (several alike) | Stack. Hint: Two to four frames for identical units. |
| `inscription` | Inscription (replaces the icon) | Inscription. Hint: Up to 8 letters, in place of the icon. |
| Legend | Labels around the mark | Labels |
| `throng` | Throng or host it serves / Parent formation | Parent throng or host / Parent formation |
| `count` placeholder | e.g. 250, or blank to add up | e.g. 250. Hint: Leave blank on a formation to total its units. |
| `direction` | Direction of march, degrees; "0 is north" | Direction of march (°); "0 = north" |
| Legend | Held by its own command: a formation's own, in no unit under it / Held by its HQ: … | Held by its own command / Held by its HQ. Hint: People and equipment of the formation itself, in none of its units. |
| `hqkit` | Wargear, in numbers / Equipment, in numbers | Wargear with numbers / Equipment with numbers |
| `scale` | Export size, percent | Export size (%). Hint: A chart exports at its top unit's size. |
| Legend | Make it your own | Customise |
| Summaries | Colours: livery, charge and rim · Words: its own number, echelon, motto and lettering · Heraldry: its own icon, badge and honours · Drawing pad: cut a mark of your own | Colours · Text · Icon, badge and honours · Draw an icon, badge or crest |
| `charge` and its first option | Icon and marks drawn in; The mark's own ink | Icon colour; Same as the outline |
| `chargecolour` | Their colour | Custom icon colour |
| `colourname` | What its colours stand for | Colour name, for the key |
| Livery legend | Livery: the field divided, the part marked out in the second colour | Livery. Hint: Divides the fill. The marked part takes the second colour. |
| `tag1`, `tag2` | Above the icon, where no mark is; Below the icon, where no mark is | Text above the icon; Text below the icon. Hint: Shown where no modifier is set. |
| `sizetext` | Size written out, in place of its marks / Echelon written out, … | Size as text / Echelon as text |
| `motto`, `deeds` | Motto, under the labels; Deeds, under the motto / Battle honours, under the motto | Motto; Deeds / Battle honours |
| `hand` and its first option | Its lettering; The chart's | Lettering; Same as the chart |
| `emblem` | Its own icon, in place of the unit type; "… or cut on the pad" | Custom icon; "Draw it below, or paste a path" |
| `emblemname`, `badgename` | What its icon shows; What its badge is | Icon name, for the key; Badge name, for the key |
| `badge` | Its badge, beside the frame | Badge |
| `pips`, `pip` | Honours, over the size marks; Each honour drawn as | Honours (0 to 10); Honour shape |
| `mirror` | Its icon turned to face the other way | Mirror the icon |
| `#own-pad-to` and its options | Where it goes; Its icon · Its badge, beside the frame · The chart's crest | Use the drawing as; Unit icon · Unit badge · Chart crest |
| Note under the pad | A click adds a point. A click on the first point closes the shape, which fills it; a click on the last point, or Enter, ends a line. Each point is worn at once, where the choice above says. | Click to add points. Click the first point to close and fill a shape. Click the last point, or press Enter, to end a line. The drawing is applied as you go. |
| `#own-pad-picture` | Wear a picture | Use an image… |
| `#own-pad-trace` | Trace a picture | Trace an image… |
| `#own-pad-keep` | Keep this mark | Save to library |
| Paste box and its button | Paste an SVG path, the d of a path; Wear the path | SVG path data; Use this path |
| `<noscript>` | This page draws with WebAssembly and needs JavaScript switched on. | This app needs JavaScript and WebAssembly to draw charts. |

Tooltips follow the same pattern: "The picked unit and all under it, kept by this browser to add
again" becomes "Saves the selected unit and its subordinates in this browser, to reuse in any
chart."

The footer's disclaimer about Games Workshop and its credits keep their meaning word for word.

### 7.4 Messages

| Today | Proposed |
|---|---|
| This page keeps 100 units at most: forget one to keep another. | The library is full (100 units). Delete one to save another. |
| Forget this kept unit? Nothing brings it back, unless it was saved to a file. | Delete this unit from the library? This can't be undone. |
| Forget this kept mark? Nothing brings it back, unless a unit still wears it. | Delete this drawing from the library? Units that use it keep it. |
| There is no mark there to keep: draw one on the pad, paste one, or choose a picture first. | There's nothing to save yet. Draw something, paste a path or choose an image first. |
| This picture is too large for the browser to paint as a PNG: a smaller export size, or a smaller chart, helps. | This chart is too large to export as a PNG here. Lower the export size, or export SVG. |
| That picture is too large to wear, even shrunk: a simpler one fits. | That image is too detailed to embed, even scaled down. Try a simpler one. |
| This browser has no room to keep the units: they are kept until the page closes. Save kept units writes them to a file. | Browser storage is full. Your library will be lost when this page closes. Use Export library to save it as a file. |
| This file's units are of the other mode: open the fantasy mode to add them to a chart. | These units belong to the fantasy mode. Switch modes to add them. |
| A chart holds 500 units at most. This one has room for 12 more, and these are 40. | A chart can hold 500 units. There's room for 12 more, and this would add 40. |
| This file is not a chart saved as JSON: it has no "unit" object. | This isn't a chart file. |

The rest of the messages in `main.rs` and `own.rs` follow these.

### 7.5 Help

From twelve paragraphs to headed lists, about 450 words in each mode, every line one sentence of
at most twenty words. Sections: Build a chart · Edit a unit · Strength and totals · Chart settings
· Customise a unit · Reuse · Save, share and export · Keys. The 40k mode adds Conventions (the two
`grim-only` paragraphs, as a list). Facts that no longer fit stay in `README.md`, and Help ends
with a link to it. Two sections written out, as the model for the rest:

> **Build a chart**
> - Select a unit in the chart to edit it in the form below.
> - Add subordinate and Add sibling start from a copy of the selected unit.
> - Duplicate copies a unit together with its subordinates.
> - Move and Delete act on a unit and everything under it. The top unit stays where it is.
> - Undo and Redo cover the last 50 changes.
>
> **Strength and totals**
> - Leave Head count blank on a formation and the chart totals it for you.
> - The total is what its own command holds plus its units. Attached units count. Supporting and
>   detached units do not.
> - Wargear written with numbers, such as "3 war engines", is totalled the same way.
> - A figure you entered that does not match the total is listed under the chart.

Hints (7.3) carry what a person needs at the field. Add no more than ten.

## 8. Decisions for the user

Put these to the user in one question, with pictures, after foundation step F6 and before any lane
starts. The first choice of each is the recommendation, and what this brief assumes.

1. **D1. Direction.** *A, Light table (recommended)*, or B, Drafting office, each shown as
   screenshots of the real page in both modes and both themes. With it: the wordmark in the app's
   own lettering (recommended) or in plain type; link previews with an Open Graph picture, yes or
   no.
2. **D2. Layout.** *Chart first, editor below (recommended)*: 6.5 as drawn. Or the same with the
   editor docked to the right from 1,600 px. Or today's order, restyled only.
3. **D3. How far the words go.** *The page only: tier 1 (recommended).* Or also tier 2: option
   labels, the words in a chart's key and the check messages, which changes the key drawn in every
   exported chart and the names of saved files, and means updating the tests that assert them. Or
   also tier 3: `README.md` rewritten to the same rules, with headings and lists.
4. **D4. Small Rust changes for presentation.** *Yes (recommended)*: lane R, listed in section 9,
   each one a few lines and none touching a chart. Or no: CSS, HTML and strings only.

Assumed without asking, and said to the user when reporting: two agents at a time at high effort
(their choice on 2026-12-18); themes follow the system, with no switch; system fonts unless B is
chosen; no new dependency; in-world vocabulary and British spelling kept; the examples and the
artwork untouched; all work on a branch, nothing pushed until the user says so.

## 9. The plan

### Suggestions, by number

Each is tagged **core** (do first), **next**, **later**, or **ask** (only on the user's word).

Layout and use (lane L):
- **U1 core.** The order of 6.5: chart within the first screen.
- **U2 core.** The app bar: logo, wordmark, mode switch, Examples menu, file actions, Help.
- **U3 core.** The toolbar in four groups, sticky, scrolling sideways on a phone.
- **U4 core.** The chart settings strip: Theme and Title in view, the rest folded, the two limits
  beside them.
- **U5 core.** The unit editor in seven headed sections.
- **U6 core.** The library as one menu or panel.
- **U7 core.** Classes split by role (T21), and the icon placeholders of 6.6 in place.
- **U8 next.** Help as a panel opened from the app bar.
- **U9 ask.** The docked editor (D2).

Identity (lane I):
- **I1 core.** The icon set.
- **I2 core.** The logo from the favicon's frame.
- **I3 ask.** The wordmark in the app's own lettering (D1).
- **I4 next.** `theme-color`, and a favicon that reads on light and dark tabs.
- **I5 ask.** Open Graph tags and picture (D1).

The system (lane S):
- **V1 core.** Tokens for both themes, and nothing outside them (rule 6).
- **V2 core.** Type: the face, the scale, two weights.
- **V3 core.** Buttons, the segmented control, fields, tick boxes, colour wells.
- **V4 core.** Tiles and disclosure rows.
- **V5 core.** The desk, the sheet, and a unit's hover, selected and focus states.
- **V6 core.** App bar, toolbar, strip, menus, panels.
- **V7 core.** The checks, library cards, help, footer.
- **V8 core.** Phone and coarse-pointer sizes.
- **V9 next.** Loading and empty states in CSS.
- **V10 next.** Scrollbars, text selection, forced colours, reduced motion.
- **V11 later.** A print stylesheet that prints the chart alone.

Words (lane C):
- **W1 core.** An inventory first: every visible string, where it lives, its tier.
- **W2 core.** Labels, buttons, tooltips, placeholders and aria-labels in `index.html`, both modes.
- **W3 core.** The strings in `main.rs` and `own.rs`.
- **W4 core.** Help, rewritten (7.5), and the hints.
- **W5 core.** `<title>`, the meta description, the `<noscript>` line.
- **W6 next.** Tier 1 tables: the names of themes, letterings, lines, borders, displays, fills.
  Light touch: "Grudge ledger: red ink on yellowed vellum" is a good name with a colon in it.
- **W7 ask.** Tier 2 (D3).
- **W8 ask.** `README.md` (D3).

Rust-side presentation (lane R, only with D4):
- **R1.** One function that shows a message in a `role="alert"` region on the page instead of
  `alert()`, cleared by the next action. `confirm()` stays: replacing it changes the flow.
- **R2.** A heading over the editor naming the selected unit, from `symbol::describe`.
- **R3.** The number of issues in the checks' heading.
- **R4.** "Exporting…" on a PNG button while it paints.
- **R5.** Class names on generated markup, only where CSS cannot reach it otherwise.

### Foundation: the orchestrator alone, before any lane

- **F1.** Branch `polish` from `main`. Run G1. Run the galleries and copy what they write to a
  baseline folder for G2.
- **F2.** Commit this file on the branch, so that worktrees have it (T18).
- **F3.** Write the two scripts of section 11, `shots` and `parity`, in the scratchpad, not in the
  repository. Run both on the untouched page and keep the results as the baseline.
- **F4.** A test beside `every_choice_has_a_host` in `src/presets.rs`: every id of 3.1 is in
  `index.html`, and so are both `data-mode` links. It turns T2 into a failed test.
- **F5.** Move the stylesheet, unchanged, out of `index.html` into `style.css`, inlined at build by
  `<link data-trunk rel="inline" href="style.css">`. Mark its sections with comments: tokens, base,
  controls, chart, editor, layout, behaviour (3.3). `shots` must come out pixel for pixel as the
  baseline, and `parity` identical.
- **F6.** Mock-ups. For each direction, a stylesheet in the scratchpad, injected into the running
  page in place of its own, and the short matrix of `shots` taken. Two agents can do this at once,
  one direction each, touching no file of the repository. Then the question of section 8, with the
  pictures.
- **F7.** Write the chosen tokens into `style.css` and the answers into section 14. Commit. Every
  lane branches from this commit.

### Waves

Structure goes first, alone on `index.html`, because moving a block and editing a word in it are
the same lines to git. Only then do style and words run side by side, in different files.

| Wave | Lane | Suggestions | Owns | Does not touch |
|---|---|---|---|---|
| 1 | **L** Structure | U1 to U8 (U9 if D2) | the elements, order, wrappers and classes of `index.html`; the layout section of `style.css`, with just enough rules for the page to stand | words, beyond new headings taken from 7.2; any `.rs` |
| 1 | **I** Identity | I1, I2 (I3 to I5 as decided) | `icons.svg` and the logo and wordmark paths, as new files; a snippet for `<head>` | `index.html`, `style.css`: the orchestrator places its snippets after merging L |
| 2 | **S** System | V1 to V10 | every section of `style.css` but the behaviour of 3.3 | markup: it asks the orchestrator for a class it cannot do without; any `.rs` |
| 2 | **C** Copy | W1 to W6 (W7 if D3) | every visible string: text and attributes in `index.html`, string literals in `main.rs` and `own.rs`, tier 1 tables | structure, `style.css`, drawing code |
| 3 | **R** Presentation | R1 to R5, if D4 | the functions it names in `main.rs`, and their elements in `index.html` | `symbol.rs`, anything drawn |
| 3 | **D** Docs | W8, if D3 | `README.md` | everything else |
| end | **Q** Review | section 11 | nothing: it reports | |

After wave 1 the page has its new order, groups, icons and logo in roughly the old skin. Show the
user: layout is cheaper to change before lane S styles it. After wave 2 it has its look and its
words. Show the user the pictures and the inventory of W1 with old and new side by side, which
they can read in a few minutes. Each wave ends in a state that could ship.

### What to give a lane's agent

It knows nothing but what the brief says. Give it:

1. The goal in two sentences, and its suggestions by number.
2. This file's path, and the sections to read: 3, 4, 5, its part of 6 or 7, its row above, 11.
3. The user's answers to section 8.
4. What it owns and what it does not touch.
5. Its gates, and how to look at its own work: build its worktree with Trunk, serve its `dist/` on
   its own port, run `shots` against it, and read the pictures. An agent that styles a page without
   looking at it produces exactly what the user is tired of.
6. A notes file outside every worktree, at a path the orchestrator gives, written as it goes. If a
   run is cut off, the notes are what is left of it.
7. What to send back: the branch and its commits, what it changed and why, what it left undone,
   which of its own pictures it is least happy with, and anything this file has wrong.

## 10. Running the agents

- **Two at a time, at high effort, never the highest.** Eight agents at the highest effort once
  used up this account's five-hour limit before one had finished. Two at a time, each keeping
  notes, has worked for some twenty runs in a row.
- **Plain subagents.** A Workflow only if the user asks for one in that session.
- **A worktree for each lane** that writes (`isolation: "worktree"`). Its first build is cold. Each
  lane commits to its own branch (`polish-l`, `polish-i` and so on: the `lane-*` names are taken,
  section 12) and pushes nothing.
- **One hand owns the look.** Lane S alone decides visual properties. Any other lane that needs a
  colour, a size or a space uses a token or asks.
- **The main checkout serves the page** on port 8765 with the `trunk-quiet` configuration, which
  ignores `.claude`. A lane serves its own `dist/` with `python -m http.server` on its own port:
  L 8771, I 8772, S 8773, C 8774, R 8775, D none, reviewers 8776 and up.
- **Merge one lane at a time** into `polish`, L before I's snippets, S before C. Run G1 to G4 after
  each. If a merge breaks a gate, send it back to the agent that wrote it with `SendMessage`: it
  still has the context, and that has been cheaper here than a fresh agent.
- **Review each wave with two fresh agents,** each on one lens, given the diff and the pictures and
  not your opinion of them. One reads the diff against sections 4 and 5 and runs `parity`. The
  other reads the pictures against the checklist of G5 and the words against G7. Reviewers change
  nothing; they report.
- **Show the user at the end of each wave:** the same views before and after, side by side. Taste
  is theirs, and they asked for a human touch, so their eye is a gate (G9), not a courtesy.
- **If the session runs in ponytail mode** (this user's often do), it governs how each thing is
  built: a CSS rule before a wrapper, a wrapper before a line of Rust, a native element before a
  hand-made one. It does not decide whether to build what the user chose in section 8.
- **Tick section 14** as each step lands, so that a session cut short can be taken up by the next.

## 11. Gates

- **G1. Tests.** `cargo test`. On 2026-12-18: 26 passed, 6 ignored, about 40 seconds. Never fewer
  passing.
- **G2. Charts unchanged.** `cargo test gallery -- --ignored` writes `target/gallery.html`,
  `target/gallery40k.html`, the `target/own-*.html` files and `target/examples/*.svg`. Compare
  with the copies of F1 by `diff -r`. Any difference is a fault, unless D3 chose tier 2, when the
  only differences allowed are the words of the key.
- **G3. Same behaviour.** The `parity` script drives the page by the hooks of 3.1, so the same
  script runs before and after. In each mode: load with an empty console; open every example and
  record its unit count, the chart's SVG and its chart file; then on one example select a unit,
  set six fields by name, add a subordinate, a sibling and a duplicate, move, delete, undo twice,
  redo, copy and paste a style, apply it to subordinates, reset it, save a unit to the library,
  add it from there, delete it, draw a closed shape on the pad, and export. Compare with the
  baseline: every exported SVG identical byte for byte; every chart file equal as parsed JSON, key
  order aside (the order of fields in a form may have changed, T5); the downloads arrive and the
  PNG decodes. Then open the saved chart file and get the same chart again. In Chrome and in
  Firefox.
- **G4. Hooks.** The test of F4 passes, and both modes load with nothing in the console.
- **G5. The pictures.** The `shots` script takes full-page screenshots and cuts them into tiles
  small enough to read. The full matrix is 2 modes x 2 themes x 4 widths (390, 820, 1280, 1920) x
  5 states: a new chart; the mode's largest example; a unit selected with every Customise section
  open and a livery chosen; help open; two issues listed and a library of two units and one
  drawing. A lane checks itself on a short matrix of eight. A fresh agent reads the full one
  against this list:
  - Is the chart on the first screen at 1280 x 800 and at 390 x 844?
  - Does each group have one primary action, and can you tell which without reading?
  - Is any text under 12 px, clipped, overlapping or cut off?
  - Do hover, focus, selected, dimmed and busy look different from one another?
  - Is each theme whole: no dark text on dark, no untouched white box, no unstyled select, colour
    well, scrollbar or file control?
  - Is each mode whole: the 40k-only fields, its wordmark, its wording?
  - Count the colours that are not the chart's. More than the accent and the warning is a fault.
  - Do labels and controls share left edges and baselines across columns? Are the gutters equal?
  - Does a dark paper have an edge on the dark desk, and a white one on the light desk?
  - Is anything from 6.8 on the page?
  - Does it look as if one person made it: one radius, one border weight, the spacing steps?
- **G6. Access.** By script: the contrast of every text and edge token pair in both themes; no
  target under 24 px; no horizontal page scroll at 320 px wide or at 200% zoom. By hand in the
  browser: Tab through the whole page in reading order with focus always visible and never under
  a sticky bar; arrow keys move through the chart's units; Ctrl+Z and Ctrl+Y work outside a text
  field; Enter ends a line on the pad; the page with `prefers-reduced-motion` and with forced
  colours emulated.
- **G7. The words.** A search of markup text and string literals for the list in 7.1 finds
  nothing. Each thing has one word (7.2). Each `data-g` pair was changed together. A fresh agent
  reads every string of the inventory with one question: would a person who designs software for a
  living have written this?
- **G8. Build and weight.** `trunk build --release --public-url ./` succeeds. The built page makes
  no request to another origin. Fonts, if any, total under 150 KB. Typing in the Cinder Wardens
  example is no slower than at the baseline.
- **G9. The user's eye,** at the end of each wave.

## 12. On this machine

Checked 2026-12-18. Windows 11; cargo 1.94, Trunk 0.22.0-beta.1, Node 22, Python 3.11 with Pillow.

- **Trunk needs `NO_COLOR=true`.** The machine sets `NO_COLOR=1`, which this Trunk rejects.
  PowerShell: `$env:NO_COLOR='true'; trunk build --release --public-url ./`. The launch
  configurations `trunk` and `trunk-quiet` in `.claude/launch.json` serve on port 8765 with it set.
- **One Trunk server on the main checkout.** If port 8765 already answers with this project, use
  it and start no second one beside it: two servers sharing `target/` have broken each other's
  builds here. On 2026-12-18 one was running as `trunk serve --port 8765 --ignore .claude`.
- **Real browsers without installing anything.** Chrome is at
  `C:\Program Files\Google\Chrome\Application\chrome.exe`, Firefox at
  `C:\Program Files\Mozilla Firefox\firefox.exe`. A Node script with no packages drives Chrome over
  the DevTools protocol (`--headless=new --remote-debugging-port=<port> --user-data-dir=<throwaway>`)
  and Firefox over WebDriver BiDi. `Emulation.setEmulatedMedia` switches `prefers-color-scheme`,
  reduced motion and forced colours; `Page.captureScreenshot` with `captureBeyondViewport` takes a
  whole page. Give each run a throwaway profile and stop only the process the script started, by
  its id. Never stop `chrome.exe` or `firefox.exe` by name: the user's own are open.
- Pillow cuts a tall PNG into tiles small enough to read.
- **`fonts/` and `misc/` are the user's**, untracked, and stay so (T17).
- **Left from the last project:** branches `customize`, `lane-*` and `worktree-agent-*`, and twelve
  worktrees under `.claude/worktrees/`. Leave them unless the user asks for a clean-up. `lane-r` is
  one of those branches, so name this job's lane branches `polish-l`, `polish-i` and so on.
- **The site is built by a newer Trunk than this machine's.** `.github/workflows/pages.yml` installs
  Trunk 0.22.2; the local one is 0.22.0-beta.1. Whatever F5 and lane I ask of Trunk (`rel="inline"`,
  `rel="copy-file"`) has to be in both, so keep to what the Trunk guide documents and check the
  first deployed build.
- **A push to `main` deploys.** Ask first, each time.
- The project's memory notes, if the session loads them, say more on each of these.

## 13. Set aside

Considered and left out, so that nobody proposes them afresh. Each can come back on the user's
word.

- **A light and dark switch on the page.** It needs a stored value and code that runs before the
  first paint at every reload. The system setting does the job.
- **Fitting the chart to the window's height by default.** It would put a scrolling sheet inside a
  scrolling page for every large chart. The user settled the sizing on 2026-12-17.
- **A search box over the 177 unit types.** A feature, not appearance.
- **A theme picker of swatches** in place of the Theme list. Each tile needs its look's paper
  under it, which is a line of Rust and a different control. Worth asking about after this job.
- **Thumbnails of the examples.** Each would be a chart drawn at load.
- **Custom `<select>` lists.** The native ones are reliable and accessible.
- **Replacing `confirm()`.** It changes the flow of two handlers.
- **Icons without labels everywhere.** Twenty-one unlabelled glyphs are harder than twenty-one
  words.
- **Rewriting code comments and `CUSTOMIZE.md`.** A large diff that no user reads.
- **Anything inside a chart:** its key's layout, its lettering, its colours.

## 14. Progress

Tick as each lands, with the commit.

- [x] F1 branch `polish`, G1 run (26 passed, 6 ignored), G2 baseline copied
- [x] F2 this file committed on the branch (`1fc1894`)
- [x] F3 `shots` and `parity` written and run on the untouched page
- [x] F4 the hooks test (`d6891d9`; 27 passed)
- [x] F5 `style.css`, inlined, pixel for pixel as before (`41bcf94`)
- [x] F6 mock-ups shown; decisions D1 to D4 put to the user, and the answers written here. The user's answers,
  2026-12-18, all four the recommendation:
  - D1: **A, Light table**, with the wordmark in the app's own lettering (I3) and link previews with an Open Graph
    picture (I5).
  - D2: **chart first, editor below**, as 6.5 draws it. No docked editor, so no U9.
  - D3: **the page only** (tier 1). No W7, no W8, no lane D.
  - D4: **yes**: lane R, R1 to R5.
- [x] F7 tokens written: mock-up A's token block, both themes, with `--bg` kept as an alias and `--paper-ink`
  (`#141414`, the preview's text on `--paper`) added. A's `--line` is a width, so today's rules now say `--ink`,
  `--ink-2` and `--rule` where they said `--fg`, `--dim` and `--line`: the page keeps its old skin, in both themes,
  until lane S. Parity identical.

Where things are (the session's scratchpad, `C:\Users\Vassilis\AppData\Local\Temp\claude\s\433033326761\scratchpad`,
which a reboot can clear):
- `tools\`: `drive.mjs` (Chrome over CDP, Firefox over BiDi), `shots.mjs`, `parity.mjs` (also `--compare`), `tile.py`,
  `samepix.py`, `sheet.py` (contact sheets), `cssdecl.py` (two stylesheets compared declaration by declaration).
- `baseline\`: `gallery\` (G2), `shots\` (the full matrix of 80), `parity-chrome\` and `parity-firefox\` (G3). Parity
  gives the same result twice, and the same in Firefox as in Chrome.
- `mockup-a\style.css`, `mockup-b\style.css`, their last pictures in `shots4\`, notes in `notes\mockup-*.md`;
  the pictures put to the user in `pick\`.

Measured on the untouched page: at 390 px the page is 422 px wide, so it already scrolls sideways on a phone (G6).
One full-matrix run in 80 showed a single pixel inside a chart differ, and a re-run matched: Chrome's rasteriser,
not the page.

Found by the mock-ups, to apply in lane S:
- Rule 9 forbids a large blurred shadow on what holds the chart, so 6.2's 24 px `--shadow` is not for `#tree`: a
  2 px and 6 px shadow, or a hairline alone.
- The tiles' hover cannot be `--surface`, the page's own ground: a `--hover` token.
- `--rule` is too faint to edge a white paper on the light desk: a `--sheet-edge` token in each theme.
- Selection and hover inside `#tree` lie on the look's paper, not on the theme: one colour in both themes that
  passes 3 to 1 on white and on the darkest paper (A's `--pick` `#d4207f`, 4.9 and 3.8; `#c2410c` gives 5.2 and 3.6).
- The behaviour section paints the phone's sticky preview with `var(--bg)`: keep `--bg` as an alias of `--surface`.
- `.export` has five jobs, not four: the pad has two rows. Moving Delete to the end of its group needs markup;
  CSS `order` would break the tab order.
- For B: Bahnschrift with `font-stretch: 87.5%` stood in for Barlow Semi Condensed. Its orange and an amber warning
  are close, so the warning stays yellow-brown.
- 6.5 puts D2's docked editor at 1,640 px, section 8 at 1,600: 1,640 is the one T10's sum allows.
- [x] Wave 1: L Structure merged (`5db4421`, `d2f1b78`). The chart starts at 235 px at 1280 x 800 (602 before) and at
  267 px at 390 x 844 (1,718 before); the phone page no longer scrolls sideways.
- [x] Wave 1: I Identity merged, its snippets placed (`e65ff65`, `819784a`): `icons.svg` (24 ids), `logo.svg`,
  `wordmark.svg` and `wordmark-40k.svg` beside the title's words, `og.png` and the link-preview tags. New behaviour
  rule: `html.grim .fantasy-only { display: none }`.
- [x] Wave 1 reviewed (diff and parity; pictures); shown to the user, who said to go on to wave 2. No behaviour fault.
  Handed to wave 2: the bars wrap and the toolbar is 1,757 px wide, so at 1280 the chart starts at 235 and Library is
  off-screen (S, with C's shorter words and a `title` on each toolbar button); the sticky offsets assume one-row
  bars (S may set the two values in the behaviour section); the wrong buttons are filled; small text and targets;
  the phone's preview is large. Fields reordered inside the forms change the order of keys in saved files, which T5
  allows; a crest drawn on the pad fills "Crest of your own", now inside the closed More settings.
- Tools changed on the way: `parity` waits 700 ms after each step, past the 300 ms after which the page files an edit
  in its history (at 250 ms a slow step in Firefox landed on either side of it); its baselines were taken again on
  the F7 page, whose behaviour matched the untouched page. `shots` keeps the scrollbar's room in its full-page
  pictures and also saves a `-vp.png` of the window alone.
- [x] Wave 2: S System merged (`dfdd98f`, `186fe29`, `c0774f7`), with `.hint` for C's hints (`cc80314`). The bars
  are one row each from 761 px (48 + 40); the Structure and History groups show icons alone below 1,680 px, and the
  files fold behind Menu below 1,260. At 1280 x 800 the chart starts at 156 px, at 390 x 844 at 226.
- [x] Wave 2: C Copy merged (`d33b656`, `f6adc0a`); the inventory (`scratchpad\inventory.md`) shown to the user.
- [x] Wave 2 reviewed (diff and parity; pictures and words); shown to the user, who said to carry on. No behaviour
  fault. Fix round, S `7c5e946` and C `7f8cd76`: fields line up across a row whatever their hints (subgrid), Help
  in a clear order, library cards even, every target at least 24 px, the 21 theme names shorter and plain, hints
  read as each field's description (`aria-describedby`), the reviewer's wordings. G2 was relaxed for the theme
  names alone: the chart SVGs stay byte for byte the same, and the gallery pages differ only in the captions that
  print a theme's name.
- Left as they are, for the user to weigh: the issue sentences of `symbol::checks` (tier 2, outside the page-only
  choice) keep the old voice, and in the fantasy mode say "personnel" and "HQ"; the library file is still saved as
  `kept-units.json` (a saved file's name, tier 2).
- [x] Wave 3: R Presentation (`0896e07`): the 14 `alert()`s shown in a `role="alert"` region on the page (a manual
  popover, so it sits above an open panel), cleared by the next click, key or edit; the selected unit named over
  the editor; "N issues to check"; "Exporting…" on a PNG button while it paints (CSS); library cards captioned by
  name and type. `confirm()` stays.
- Wave 3: D Docs is not run: D3 chose the page only.
- [x] Final review by two fresh reviewers on the release build: no blocking fault. Fixed in `6cc8bb0`: a message also
  clears at a key, so Tab never leaves focus under it; a unit named as its type is said once; the drawing card's
  button says Use; dimmed controls dimmed by colour (6.4), so a focus ring on one stays whole; two placeholders
  shortened; six wordings.
- [x] G1 to G8 on a release build, in Chrome and in Firefox: G1 27 passed, 6 ignored. G2 the ten examples and every
  drawing in the galleries byte for byte the same, the gallery pages differing only in the theme-name captions.
  G3 parity identical in both browsers on the release build of `6cc8bb0`. G4 the hooks test, and a clean console in
  both modes. G5 the 80-picture matrix read by a fresh reviewer: the chart starts at 156 px at 1280 x 800 and at
  226 px at 390 x 844. G6 contrast, 24 px targets (44 tall on touch), no sideways scroll at 320 px or at 200%,
  forced colours, reduced motion, Tab order, Ctrl+Z and Ctrl+Y, the arrow keys and Enter on the pad. G7 none of
  7.1's words in anything a person reads. G8 the release build succeeds, makes no request to another origin, its
  WebAssembly is 765 KB (762 KB before), and typing in Cinder Wardens is as quick as before.
- [x] Before-and-after pictures shown to the user; the user asked about merging to `main` and pushing.
- [x] Added on the user's word, as a session of its own (`001ca95`): the issue sentences of `symbol::checks` in plain
  words, each mode in its own terms (head count and its own command in fantasy, personnel and HQ in 40k), their
  tests with them. Every drawing stays byte for byte the same; `own-key.html` differs only in the issues it lists.
- Left for the user to weigh, none of them in this job's scope: picking a livery with the default second colour lists
  a contrast issue at once; the library file is still saved as `kept-units.json`; at 320 px Help takes a row of its
  own in the app bar; in forced colours the cut corners break a primary button's border into strokes; `README.md`
  still describes the checks in the old voice (D3 left it out).
