# Making each unit one's own: a brief for a multi-agent session

Written 2026-12-18 against commit `825f0fc` on `main`. Every statement about the code below was
checked against that commit. Function names are given instead of line numbers, since lines move.

The request, in the user's words: *"Right now it produces good ORBATS but I want to add functionality
for a user to make each unit their own."*

**How to read this.** The session that runs the work (the orchestrator) reads all of it. An agent given
one lane reads sections 3 to 6, its own lane in section 9, and the gates in section 11. Section 8 is
the catalogue of suggestions; section 9 turns it into work.

Contents: 1 the goal · 2 where a unit stands today · 3 how the app holds a unit · 4 house rules ·
5 traps · 6 adding a field · 7 decisions for the user · 8 the suggestions · 9 the plan ·
10 running the agents · 11 gates · 12 on this machine · 13 set aside · 14 progress

---

## 1. The goal

Today a unit is assembled from fixed tables: one of some 180 icons, one mark above, one below, one of
three tones or a single custom colour, eight labels in fixed places. Two charts of the same army look
alike whoever made them. The aim is that a user can give a unit:

- **its own colours**: livery of two colours, the icon in a colour that reads on it, a rim;
- **its own words**: a number or rune inside the frame, a motto, its honours, an echelon named as
  the user's own setting names it, its own lettering;
- **its own heraldry**: a device the user drew, pasted or traced from a picture, worn as the icon,
  as a badge beside the frame, or as the chart's crest;
- and can **reuse** all of it: copy a look from one unit to another, dress a whole formation alike,
  keep a unit or a branch to use again in another chart.

Done means: all of that works in both modes; every chart made before draws exactly as it did;
links, JSON files, SVG and PNG carry everything; the key names what a chart shows; the README and
the page explain it; the tests cover it, hostile input included.

## 2. Where a unit stands today

| | A user can set, per unit | Fixed, or missing |
|---|---|---|
| Frame | its folk (26, fantasy) or service (15, 40k); NATO looks shape it by standing | no shape of one's own; one line weight; dashed only as the status "expected" |
| Colour | fill: light, medium or dark of its standing, none, or one custom colour | outline, icon, marks and labels share one ink, the look's or (on an unfilled mark) the standing's dark tone, and no colour of the user's reaches them; no second colour; the outline looks (`ranger`, `overlay`) ignore fill and colour altogether |
| Icon | one of 177 (fantasy) or 64 (40k), or an inscription of up to 8 letters in its place | none of one's own; never icon and inscription together |
| Marks | one above the icon (27 / 13), one below (37 / 20) | no text in a slot, no mark of one's own, no honours |
| Size | 11 (fantasy) or 13 (40k) echelons | no echelon of one's own, no renaming |
| Labels | eight texts at fixed places (seven of 40 letters, the strength of 12), all shown or all hidden; a direction of movement | no further lines, one line each, one lettering for the whole chart; Latin letters only, accents dropped, other scripts drawn as a box |
| Heraldry | nothing | |
| Reuse | a new unit starts as a copy of the picked one | no copying a look to another unit, no copying a branch, no kept units |

Chart-wide, not per unit: the look (7 fantasy, 14 40k), frames (40k only), lettering, lines, border,
crest (5 built in for the fantasy mode, 4 for 40k), seal, display, title, marking, motto (the look's
field `footer`), key.

## 3. How the app holds a unit

1. **One renderer, no web APIs.** `symbol::render(get)` draws one mark as a whole SVG document.
   `symbol::chart(units)` draws every mark with `render`, reads each one's size from its viewBox, lays
   them out (`layout`), joins them with lines (`wire`), and adds the key (`legend`, `key`) and the
   trappings (`decorate`). `cargo test` runs all of it natively, so a renderer change needs no browser.
2. **A unit is a bag of named strings.** `get: &dyn Fn(&str) -> String` gives a field's value, `""`
   when unset. There is no unit struct. A field exists because a form control has that name.
3. **The two forms are the schema.** `<form id="mark">` in `index.html` holds a unit's fields,
   `<form id="look">` the chart's. The page keeps each unit as `(depth, the mark form's query string)`
   in `Page.units` (`src/main.rs`); the form edits the picked one.
4. **Lookup.** A unit's own field, else the look's field of that name: see `Page::mark` and
   `Page::chart` in `main.rs`, and `open` in the tests of `presets.rs`.
5. **Links.** `symbol::to_link`, `from_link`, `pack`, `unpack`. The head of a link is the look's
   fields and the top unit's in one list; every other unit follows as `&sub=<depth>&<its fields>`. The
   address bar holds it deflated, as `chart=...`.
6. **JSON.** `fields`, `object`, `flatten`, `Page::json` and `Page::link` in `main.rs` turn form
   fields into objects and back, whatever the fields are. **A new form field needs no JSON code and
   no link code.**
7. **Pickers come from the renderer's tables.** `symbol::choices(mode)` returns each pick-one field
   with its options. The page fills a `<select name=...>` with them or, where there is none, builds
   picture tiles into the element with that id, each tile drawn by `render`.
8. **Art.** `art::Frame {id, label, d, dy, bx, by}` and `art::Art {id, label, span, stroke, fill}`,
   in `art.rs` (fantasy) and `imperial.rs` (40k); `symbol::kit(mode)` picks the tables. A look is an
   `imperial::Style`: paper, ink, line, three tones for each of four standings, and its own lines,
   border, crest and seal.
9. **The geometry of a mark.** A 200 x 200 canvas, the frame around (100, 100). The icon in a box
   72 x 48 at (100, 100 + `dy`); the two marks in boxes 32 x 14, 34 above and below it. Size marks
   over the frame, then bracket, chevron and strength, each stacked on the last. The staff and the
   arrow under it. Four label rows each side, 28 apart, capitals 20 tall: on the left, top to bottom,
   sighted, location, wargear, name; on the right the (+) or (-) mark, commander, notes, throng.
   The picture is cut to what is painted, plus 4.
10. **Straight strokes only.** Every path is `Mx,y`, `Lx,y` and `Z`. Text is drawn as glyph outlines
    (the pen, `art::FONT`, or the faces in `typefaces.rs`); there is no `<text>` and no font at
    view time.
11. **What a chart adds up.** `tallies` (strengths), `checks` (what does not add up, listed under
    the chart; every example must come out clean), and the key, which shows each thing the chart uses.
12. **Exports.** SVG as a data URL; PNG by painting that SVG onto a canvas at four times its size,
    only when its button is clicked (`png` in `main.rs`); JSON; the address bar.

Already here, to use before writing anything new:

| Need | Use |
|---|---|
| Draw anything | `Canvas::place`, `stroke`, `solid`, `art`, `text`: they also grow the bounding box |
| A double line or rim | the `"double"` arm of `wire`: the line drawn wide, then cut down its middle |
| Where a stroked corner reaches | `tips(pts, width)`, called with the real stroke width |
| Where a frame's edge is at an x | `span(pts, x)` |
| Scale or mirror a path | `stretch(d, sx, sy)` |
| Measure text before drawing it | `set(t, hand)`; the inscription in `render` shows how to fit a width |
| Break text in two, or into lines | `halve`, `wrap` |
| A chart-wide choice with the look's own as default | `knob` |
| A new picture picker | a table in `choices()` and one `<div id=... class="tiles">` (T3, T4, T19) |
| A key entry | `put` and `sample` inside `legend` |
| Keep something in the browser | `Page::fit` (localStorage, and carrying on without it) |
| A unit or a branch as a file | `flatten`, `fields`, `object`, `Page::json`, `Page::link` |
| Dim a button that would do nothing | `Page::idle`, `Page::able` |
| Cut a curve into straight runs | `Grid::bend` in `examples/outline_fonts.rs` |
| Test a mark | `mark`, `check`, `paths`, `painted`, `inside`, `grim_chart` in `symbol::tests` |

## 4. House rules

These hold for every agent and every change.

1. **Old charts draw the same.** Every existing link, file and example renders byte for byte as
   before, unless a lane's brief says changing it is the point. New fields are empty by default, and
   empty means today's drawing. Gate G2 checks it.
2. **Straight strokes only.** Inside a mark: `<path>` elements of `M`, `L`, `Z` and nothing else. No
   `<text>`, `<g>`, `<image>`, `<clipPath>`, transform, curve, gradient or filter. `tests::check`
   counts on it. (Pictures, if the user wants them, are the one exception: see P1.)
3. **All input is hostile.** Links pass between strangers. Text reaches the SVG only as glyph
   outlines or through `symbol::esc`; a colour only after the hex check; a number only if finite; a
   path only written out again from parsed numbers. Every free-form field gets a case in
   `hostile_input_stays_inert`.
4. **No panic on a user's data.** The build has `panic = "abort"`: a panic is a dead page. No
   `unwrap` on anything a link, a file, storage or a user's clicks can shape.
5. **Nothing grows per redraw.** The page redraws at every keystroke: no `Box::leak`, no cache that
   only fills.
6. **No new dependency, no JavaScript, no framework.** The page's logic is Rust through `web-sys`.
   A new DOM API is a feature line in `Cargo.toml`. Ask the user before departing from this.
7. **Never run `cargo fmt`.** Long lines are the style here and the tables are `#[rustfmt::skip]`.
   Formatting rewrites every file and breaks every merge.
8. **`src/typefaces.rs` is written by a program**, `cargo run --example outline_fonts`. Never by hand.
9. **Comments.** Every item keeps a `///` comment that says what it is and why, in the plain voice
   of the code around it. A deliberate shortcut with a known ceiling is marked `ponytail:` with the
   ceiling and the way up, as `PLAIN` in `symbol.rs` is.
10. **What a chart shows, its key names.** Anything new that can appear on a chart gets a key entry.
11. **Both modes.** A feature works in the fantasy mode and in 40k unless it makes no sense in one.
    A caption that differs between them carries the 40k wording in `data-g`.
12. **The words are part of the feature.** A paragraph in `README.md` and a sentence in the page's
    "How the chart works", in the voice already there.
13. **Git.** Stage files by name, never `git add -A` or `commit -a`. Never push: a push to `main`
    publishes the site. Leave the user's own uncommitted change to `.gitignore` alone. Commit
    messages read "Area: what changed", as `git log` shows.
14. **Examples.** The three regimental charts (Cadian 412th, Siege of the Hadron Bastion, XIV
    Armoured) follow conventions the user settled over several rounds of review. Do not restyle them
    without the user's say.

## 5. Traps

Things that are not obvious from the code and cost time when met unprepared.

- **T1. One namespace for both forms.** The head of a link holds the look's fields and the top
  unit's in one list, and on load `main()` deletes from the top unit every name the look form sends. A
  unit field named like a look field, or the other way round, loses the top unit's value at every
  reload: silently, and for the top unit alone, so a quick test on another unit passes. (On the other
  units, a unit's field hides the look's of the same name even when it is empty.) Names are
  unique across both forms. So a unit's own lettering cannot be called `lettering`: section 8 calls
  it `hand`. Also taken: `sub` and `chart` (the link's own words), `mode`, `subordinates`, `attached`.
- **T2. A colour well is never empty.** `<input type="color">` always sends a colour; the one
  there now sends `#c9a227` for every unit. Read the control that switches a colour on
  (`fill=custom`), never whether a colour is set. The rule that hides a well until its switch is on
  is one line of CSS for each switch: see `.custom` in `index.html`.
- **T3. A table in `choices()` without a host kills the page.** `Page::open` unwraps the
  `<select name=...>` or the element with that id for every entry. Add the control in the same
  commit. Native tests do not see it; foundation step F2 adds one that does.
- **T4. The examples test knows only some kinds of control** (`fields` in `presets.rs`): a
  pick-one field listed in `choices()`, a checkbox, a number (it needs `min` and `max`), `stack`, a
  colour (lower-case `#rrggbb`), a text field (it needs `maxlength`, and every letter must be one of
  `art::FONT`'s). A textarea, a range, or a select the page fills itself panics the test as soon as
  an example uses it. Stay within those kinds, or teach `fields` the new one in the same lane. It
  knows a picker of tiles by `class="tiles"`, spelt exactly so and with no second class.
- **T5. The key's samples carry only some fields.** `sample` in `legend` passes `mode`, `style`,
  `frames`, `lettering`, `folk`, `standing`, `fill` and `colour` from the unit and blanks the rest.
  A new field shows in no sample until it is added there, and in every sample once it is.
- **T6. `Canvas.ink` is `&'static str`.** A colour from a field is not. Foundation step F3 gives
  `Canvas` a lifetime. `decorate` and `key` swap `c.ink` to the look's line colour and back.
- **T7. A frame is not always one closed ring.** `spirit` is eight open strokes, filled through a
  closed copy (the `!frame.d.contains('Z')` branch of `render`); `coalition` is a box and an open
  back plate in one path; `points(frame.d)` runs all subpaths into one list. Whatever clips, insets
  or hatches a frame is tried on all 45 (26 folk, 15 services, 4 NATO), at stack 1 and 4.
- **T8. Tests find paths by position.** `layout_holds` takes the first `stack` paths of a mark
  for its frames; `chart_keeps_its_marks_apart` takes the first path of a chart for its lines. With
  every new field empty, the order of paths must not change.
- **T9. Width is spent.** `examples_open_whole` fails a chart wider than 4512. Today: XIV
  Armoured 4495, Throng of Duragrim 4485, Cadian 4426, Hadron Bastion 4321, Cinder Wardens 4116, Task
  Force Sable 3899, Horde 3729, Alliance 3586. Anything that widens a mark by default fails it. A
  feature that is off until asked for does not, until an example uses it.
- **T10. A text input drops line breaks, and `maxlength` does not bind a value set by script.**
  Links and files get past it, so the renderer caps on its own: text by `MAX_TEXT` (48) in
  `letters`; a path field needs a cap of its own. `symbol::esc` deletes control characters, line
  breaks among them.
- **T11. A value set by script fires no `input` event**, and the page redraws on `input`. Code
  that writes into a field (the drawing pad, pasting a look) sends the event itself or calls the
  redraw directly.
- **T12. A control with a `name` inside either form is part of every chart, link and file.**
  Scratch controls (the pad's tools, a paste box, a file picker) carry no `name`, as Max width and
  Max height do.
- **T13. Rust parses `1e999`, `inf` and `NaN` as numbers**, and `Canvas::place` writes out whatever
  parsed. Check `is_finite` and clamp before a user's path reaches it.
- **T14. A worktree lacks what git does not track**: `fonts/` (only the outliner needs it),
  `.claude/launch.json`, `target/` (its first build is cold), and this file while it is uncommitted.
  The committed `.gitignore` does not list `fonts/` or `misc/`; only the user's uncommitted change
  does. Fonts copied into a worktree are one `git add -A` away from a public repository, and they
  are free for personal use only, or carry no licence at all: they are not to be published.
- **T15. Add subordinate and Add sibling copy the picked unit whole** (`symbol::edit` clones an
  opaque `T`). A new unit already wears its parent's look, and later changes to the parent do not
  reach it.
- **T16. Storage may be missing.** `local_storage()` can be `None` or fail in a private window.
  Do as `Page::fit` does.
- **T17. The key can only write the pen's letters:** `A-Z 0-9 . , - + / ( ) ' : ! ? & " ; # % * =`
  and `±`. The label of anything a key may show keeps to them. `every_choice_renders` checks the
  tables it lists at its end; a new table whose labels a key may show joins that list.
- **T18. `Page::pick` opens the first `<details>` of the mark form that holds anything `:checked`.**
  It is meant for the groups of unit types, and a ticked box, a picked tile and the chosen option of
  any `<select>` all count as checked. A new `<details>` holding one of them would spring open at
  every pick in 40k, whose unit types have no groups, and in the fantasy mode whenever the picked
  unit has no type. Foundation step F5 narrows the selector.
- **T19. Of a picker's tiles the page ticks the first, and only when the picker's element starts
  empty.** That tile is every unit's default. So the table of a new picture picker begins with its
  "none" entry (id `""`), or its element carries a None tile of its own in `index.html`, as the Unit
  type picker does. A tile is drawn by `render` with that one field set and every other empty, so
  each choice must show for what it is without help from another field.

## 6. Adding a field

A per-unit field touches these places, in this order. Chart-wide fields go in `#look` instead.

1. **`index.html`**: a named control in `<form id="mark">`, inside the block its lane owns (F5). A
   text field needs `maxlength`, a number `min` and `max`. Add `data-g` if the 40k wording differs.
2. **`symbol::choices()`**: for a pick-one field, its table. The page then builds the options or
   tiles, and `every_choice_renders` draws every id of it without being told.
3. **`symbol::render()`** (or `decorate`, for a chart-wide one): read it with `get("name")`.
4. **`symbol::legend()`**: a key entry if it can show on a chart; `sample`'s list if samples need it.
5. **`symbol::describe()`**: only if it should be in the title, the file name and what a screen
   reader hears.
6. **`symbol::APPEARANCE`** (F6): if it is part of a unit's look, so copying a look carries it.
7. **Tests**: a row in `layout_holds`' `extras` if it draws around the frame; a case in
   `hostile_input_stays_inert` if it takes free text, a colour or a path; the lane's own gallery.
8. **`README.md`** and the page's hint.

Nothing to do for links or JSON.

Field names are short lower-case words without separators, as `hqcount` is. Section 8 fixes the
names of the new ones so that lanes working apart agree; change one only through the orchestrator.

## 7. Decisions for the user

Put these four to the user in one question before any work starts. The first choice of each is the
recommendation, and what this brief assumes.

1. **May a unit carry a picture (a photo, a scanned badge)?**
   *No: strokes only (recommended).* A user's artwork comes in drawn on a grid, pasted as a path, or
   traced from a picture into straight strokes. That keeps links, the tests and the cut look.
   *Yes:* lane P, with what it costs listed under P1.
2. **How far this time?**
   *Colours, reuse and words (waves 1 and 2), then heraldry (wave 3) (recommended).*
   Or the first two waves only; or everything, the optional lanes included.
3. **The examples.**
   *One new small example in each mode that shows the new things, the present ones left as they are
   (recommended).* Or dress present examples in the new things; or leave the examples alone.
4. **Agents at once.**
   *Two (recommended): see section 10 for why.* Or more, if the usage limit has room now.

Assumed without asking, and said to the user when reporting: Rust only, no new dependency; dressing
units alike is done once on request, not inherited live (R2 says why); all work stays on a branch,
and nothing is pushed until the user says so.

## 8. The suggestions

Each is tagged **core** (do first), **next**, **later**, or **ask** (only on the user's word).
"Fields" are the names to use.

### Colours: a livery (lane A)

- **C1. Charge colour** · core · fields `charge` (pick: as the mark, or `custom`), `chargecolour`.
  The icon, the two marks, the inscription and any slot text in a colour of their own. Only what
  lies inside the frame: labels, size marks, staff and arrow stand on the paper and keep the mark's
  ink (`ink` in `render`: the look's, or the standing's dark tone on an unfilled mark), or a light
  charge chosen for a dark fill would vanish on white paper. `c.ink` is swapped for the inside of
  the frame and back, as `decorate` swaps it for the marking (T6).
- **C2. Second colour and a division of the field** · core · fields `livery` (picture tiles; not
  named `division`, which is an echelon in 40k), `colour2`. Halved (left and right), halved (top and bottom), quartered, bend, bend the other way,
  a stripe down the middle, a bar across, the top third. Each is the frame's outline cut by one or
  two straight lines (clip the polygon against a half-plane; a concave outline may come back with
  zero-width bridges along the cut, which do not paint) and filled in the second colour between the
  fill and the stroke. No `<clipPath>`. Today a frame's fill and its stroke are one path: with a
  division set they become two, the division between them, and with none set the one path stays
  (T8). With no second colour given, as in the picker's own tiles (T19), the division is drawn in
  the standing's dark tone. This is the mark of a Space Marine Chapter or a Dwarf clan. See T7. On
  a stack, every copy wears it.
- **C3. Rim** · core · field `rim`: plain, heavy, double. Double is `wire`'s trick: the outline drawn
  wide, then cut down its middle in the fill's colour (the paper's when there is no fill). The
  bounding box grows by the real stroke width: `tips` and the `pad` of `place`.
- **C4. Custom colours in the outline looks** · core. In `ranger` and `overlay` the first arm of
  the fill `match` in `render` wins, and Custom colour does nothing, without a word. Let a custom
  colour be the mark's ink there, in place of the standing's dark tone. It changes no example (none
  uses both); check with G2.
- **C5. A colour that cannot be read** · next. Where the charge colour and the fill, or the two
  fills, stand closer than about 3 to 1 in contrast, say so in `checks()`, as the chart already
  says what does not add up. A line under the chart, not a silent correction. Every example must
  still come out clean.
- **C6. What a colour stands for** · next · field `colourname` (24 letters). "2nd Company", "Clan
  Ironhand". A unit with a custom colour and a name for it puts a swatch and that name in the key,
  once for each name.
- **C7. Colours already used, offered again** · next · no field. A `<datalist>` of the custom
  colours in the chart, rebuilt at each draw, named by every colour well's `list` attribute. Chrome
  offers them as swatches in the picker; check Firefox, and treat it as a nicety.
- **C8. Hatching** · later · field `hatch`: diagonal, crossed, upright. Lines cut to the frame, for
  the black-and-white looks where colour tells nothing apart.

### Words: its own name for things (lane W)

- **W1. Text in a slot** · core · fields `tag1`, `tag2` (4 letters each). A company's number, a
  clan's rune, "IX", above or below the icon, fitted to the 32 x 14 box as the inscription is fitted
  to its line. Drawn where no mark is picked for that slot.
- **W2. An echelon written out** · core · field `sizetext` (6 letters). Written where the size
  marks stand, in their place. It sets `top` and `half` in `render` as the marks do, so the bracket,
  the chevron and the strength still stack on it.
- **W3. Echelons named as the setting names them** · next · look field `sizenames` (120 letters),
  written `company=Clan, regiment=Great clan`. The key and `describe` use the names. Read it
  forgivingly: a pair it cannot read is skipped. The same reader can later serve `folknames` and
  `standingnames` (`dwarf=Ironfolk`), for a setting with folk of its own.
- **W4. Motto and deeds** · core · fields `motto`, `deeds` (40 letters each). Two more rows, drawn
  only when set. (The chart's own motto is the look's field `footer`, so the name is free: T1.) Rows
  may only grow downward: above, a long strength reaches over them. Reckoned for every frame, stack
  and bearing, though not yet a test: two rows under the right-hand labels stand clear of the staff,
  the stacked copies and the arrow on all 45 frames, by as little as 2 on the NATO neutral frame and
  5 on the giant's. Under the left-hand labels the ground is not clear: with the staff on a frame's
  lowest left corner, an arrow pointing west or north-west crosses it on 27 of the 45, since the
  arrow reaches 66 from its foot. Prove whichever is chosen with new rows in `layout_holds`.
- **W5. Its own lettering** · next · field `hand`: the chart's, or any of the mode's letterings.
  Read ahead of `lettering` where `render` makes its canvas, and only there: `legend`, `key` and
  `chart` call `hand()` with the top unit's fields for the key and the title, and those stay in the
  chart's lettering. Not named `lettering`: T1.
- **W6. Long names on two lines** · next · look field `wrap` (a tick box, off by default). `halve` already breaks text at its most even space. A name
  over a set width takes two lines, which narrows wide charts; the label fields can then take
  `MAX_TEXT` (48) letters instead of 40. Off by default, or it moves the examples: T9.
- **W7. Less on the chart** · later. Further choices in `DISPLAYS`: names and strengths only; no
  notes. One table row each, and a condition in `render` beside the one for `org`.
- **W8. Reading a mark** · later. One more key entry: a bare frame with the name of each field
  written where that field stands, for the fields the chart uses. With more rows on a mark, a
  reader needs it.

### Heraldry: its own device (lanes E0, E1, E2)

- **H1. The format** · core. A device is a path in the art's own grammar: `Mx,y`, `Lx,y`, `Z`.
  A subpath that closes is solid; one left open is a stroke. So one text field holds a whole
  device, it is editable by hand in a JSON file, and its letters are all the pen's (T4). A new
  module `src/own.rs` reads it: split at `M`, `L` and `Z` and not at spaces (T10); finite numbers
  only (T13); at most 150 points and 12 subpaths (a field of 1200 letters holds about 150 points in
  whole numbers, about 100 with a decimal each); scaled to fit its box with its shape kept, and
  centred. Whatever it cannot read, it drops, and what it hands on is written out afresh, one space
  between its points, as `Canvas::place` reads a path. An empty result falls back to the built-in
  icon.
- **H2. Its own icon** · core · fields `emblem` (1200 letters), `emblemname` (24, for the key).
  Drawn in the icon's box in place of the picked icon, in the charge colour. It is also the answer
  to every unit type the tables lack.
- **H3. A badge beside the frame** · core · fields `badge` (1200), `badgename` (24). The regiment's
  badge on each of its units, while the icon still tells the unit's role: this, not H2, is what
  most users will want. It needs ground: the rows under the right-hand labels are the clearest
  (see W4, which wants the same ground: settle between them who has which row), and a corner of
  the frame is the other candidate. Try both in the gallery, on all 45 frames, with and without a
  stack, a staff and an arrow.
- **H4. Its own crest for the chart** · core · `("own", "Your own", "")` in both `CRESTS` tables and
  look field `crestown` (1200). Drawn where `decorate` draws a crest. `grim_chart_wears_its_look`
  expects every crest of the tables to draw something: give its loop a `crestown` for this one.
- **H5. Honours** · next · fields `pips` (a number, 0 to 10) and `pip` (the kind: star, skull, rune,
  notch; a small table in each mode's art). A row of small marks, drawn as size marks are. The safe
  place is over the size marks, stacked by the same `top` and `half` that the bracket and the
  chevron stack on, so that nothing meets it; whether they read there as honours and not as an
  echelon is for the user to see in the gallery.
- **H6. A pad to cut a mark on** · core (lane E2). A grid as large as the icon's box. A click adds
  a point, snapped to the grid; a click on the first point closes the shape, which makes it solid;
  Enter ends an open stroke; Undo takes the last point; Clear. A choice says where it goes: icon,
  badge or crest. It writes the path into that field and tells the page (T11). Its own controls
  carry no names (T12). The text field stays as the way in for a keyboard, and for pasting.
- **H7. Paste an SVG path** · next. `own::import` takes a `d` attribute as other programs write it:
  absolute and relative `M L H V Z`, and curves cut into straight runs the way `Grid::bend`,
  `quad_to` and `curve_to` in `examples/outline_fonts.rs` cut a font's. Arcs may be refused, with a
  sentence saying so.
- **H8. Trace a picture** · later. A file picker (no name) puts the picture on a canvas; `own::trace`
  takes the pixels, thresholds them, follows the outlines and thins them until they fit the point
  cap. The result is an ordinary device, so it travels in links and files, and nothing else in the
  app needs to know about pictures. Bringing one's own badge this way costs none of what P1 costs.
- **H9. Its own frame** · ask. A closed outline drawn on the pad. `frame_of` returns
  `&'static Frame`, so this needs frames that can be owned, and an outline that is checked: closed,
  not self-crossing, the icon's centre inside it. Large for what it gives.
- **H10. The icon turned to face the other way** · later · field `mirror` (a tick box).
  `stretch(d, -1.0, 1.0)` mirrors an art about its own middle: for two wings that face one another.
- **P1. Pictures** · ask (decision 1). An `<image>` holding a data URL breaks rule 2 and the tests
  that count on it. It cannot travel in a link: the page rewrites the address at every change, the
  app refuses a link that unpacks to more than 4 MB (`MAX_UNPACKED`), and a few pictures are that.
  So pictures would live in the JSON file and in the browser's storage, and a link would open with
  gaps. A picture must be shrunk on the way in and be a PNG, JPEG or WebP data URL, never a web
  address: that would be fetched whenever the chart is shown, telling its host who is looking, and
  it would be missing from the PNG, since a picture inside an SVG that is itself used as an image is
  not loaded.

### Reuse: so that forty units are not forty times the work (lane R)

- **R1. Copy a look, paste a look** · core. Two buttons. The copy lives in the page's memory; no
  system clipboard. `symbol::APPEARANCE` says which fields are a unit's look.
- **R2. Dress all under it alike** · core. One button: every unit under the picked one takes its
  look. Preferred to live inheritance, where a unit would follow the unit above until told
  otherwise. That needs a third state on every field ("as the unit above"), the lookup of section 3
  changed in three places, and Add subordinate (T15) taught not to copy. One click as often as
  wanted gives nearly all of it.
- **R3. Copy a unit with all under it** · core. A sixth operation in `symbol::edit`, for building
  three companies alike. `Page::idle` tries every operation on a chart of `()`, so it stays generic.
  Tested where the other five are, in `chart_is_built_and_kept`.
- **R4. A branch as a file** · core. "Save this unit as JSON" (the picked unit and all under it)
  and "Add from JSON" (a file's `unit` goes under the picked one). The chart file's own format, read
  by `flatten`; refuse a file of the other mode as `open_json` refuses a bad one; never past
  `MAX_UNITS`.
- **R5. Your units** · next. Kept branches in localStorage under `order-of-battle-units`, shown as
  a row of tiles drawn by `render`: add one under the picked unit, or forget it; save all of them as
  one file and open one. Mind T16.
- **R6. Your marks** · next (with E2). Kept devices in the same way, under `order-of-battle-marks`.
- **R7. Undo** · next. The page already knows the whole chart as one link string each time `save`
  runs. Keep the last 50 in memory; Ctrl+Z and Ctrl+Y walk them.
- **R8. Clear this unit's look** · next. One button: the `APPEARANCE` fields back to their defaults.

### The key, the checks, the examples, the words (lane K)

- **K1.** Key entries for everything above that a chart shows: the division of a field, a named
  colour (C6), a device with its name (H2, H3), honours, the heavy and the double rim.
- **K2.** `checks()`: units alike in folk, type and wargear are compared by their marks today; a unit
  with its own device counts as a type of its own.
- **K3.** Examples, as decision 3 settles. If new ones: about a dozen units each, in a look with
  room to spare. `presets.rs` lists every file of `presets/`, each named after its chart.
- **K4.** `README.md` and the page's "How the chart works".

### Letters of other scripts (lane L, optional)

- **L1.** · ask. Accented Latin letters lose their accents and other scripts are drawn as a box:
  `PLAIN` in `symbol.rs` says so in a `ponytail:` note. Greek and Cyrillic capitals are straight
  strokes for the pen (`art::FONT`), and many share a Latin shape. `every_choice_renders` requires
  every typeface to have every letter of the pen, so `typefaces.rs` must be written again by the
  outliner, which draws with a broad nib the letters a font lacks. That needs `fonts/`, which only
  the main checkout has: T14.

## 9. The plan

### Foundation: the orchestrator alone, before any lane

Small, and every lane stands on it.

- **F1.** Branch `customize` from `main`. Run G1, and copy the galleries of the untouched tree to a
  folder for G2.
- **F2.** A test that every name `choices(mode)` returns has a host in `index.html`: a
  `<select name=...>` or a tiles element with that id. `presets.rs` already reads the page's forms
  (`form`, `attr`). This turns T3 from a dead page into a failed test.
- **F3.** `Canvas<'a>` with `ink: &'a str` (T6). Output must not change by a byte.
- **F4.** Lift the hex check out of `render` into a function that the lanes share.
- **F5.** In `<form id="mark">`, one fieldset, "Make it your own", holding four `<details>`, each
  with its summary and nothing else yet, under the ids `own-colours`, `own-words`, `own-heraldry`
  and `own-pad`. Each lane writes only inside its own, which keeps `index.html` from being fought
  over. Before that, narrow the selector in `Page::pick` to `#icon details:has(:checked)`, which
  changes nothing today (T18).
- **F6.** `pub const APPEARANCE: &[&str]` in `symbol.rs`, starting with `fill` and `colour`. Each
  lane adds its own names to it.
- **F7.** The galleries: each lane writes its own ignored test, `gallery_<lane>`, to its own file,
  `target/own-<lane>.html`. Nobody edits `gallery()` itself.
- **F8.** Commit. Every lane branches from this commit.

### Waves

One lane in a wave works in `render`; the other works somewhere else. That is what keeps two agents
out of the same function.

| Wave | Lane | Suggestions | Owns | Shared files it may touch, and where |
|---|---|---|---|---|
| 1 | **A** Colours | C1 to C4, C7, C8, and the field of C6 | the fill and frame part of `render`; its helpers; `own-colours` | `choices()`, `APPEARANCE`, `sample` in `legend`: its own lines only |
| 1 | **R** Reuse | R1 to R4, then R5, R7, R8 | `main.rs`; the chart's row of buttons in `index.html`; the sixth operation in `symbol::edit` and its test | `Cargo.toml` features |
| 2 | **W** Words | W1 to W7 | the size and label parts of `render`; `hand()`; `own-words`; `sizenames` and `DISPLAYS` on the look | `choices()`, `APPEARANCE`, `describe`, and the echelons' names in `legend` |
| 2 | **E0** Device engine | H1, H7, H8 (the pure parts) | `src/own.rs` and its tests, and nothing else but the `mod own;` line | none |
| 3 | **E1** Devices on the mark | H2 to H5, H10 | the icon part of `render`; the crest in `decorate`; `own-heraldry`; the pip tables | `choices()`, `APPEARANCE`, both `CRESTS`, the crest loop of `grim_chart_wears_its_look` |
| 3 | **E2** Pad and import | H6, and the page side of H7, H8, R6 | `own-pad` in `index.html`; its code in `main.rs` | `Cargo.toml` features |
| 4 | **K** Key, checks, examples, words | K1 to K4, C5, the key entry of C6, W8 | `legend`, `key`, `checks`, `presets/`, `README.md`, the page's hint | everything, alone |
| any | **L** Other scripts | L1 | `art::FONT`, `PLAIN`, `typefaces.rs` through the outliner | in the main checkout only (T14) |
| ask | **P** Pictures | P1 | as decision 1 settles | |

What waits on what: everything waits on the foundation. E1 and E2 wait on E0. E2 writes into the
fields E1 adds, by the names fixed in section 8, so the two can run together. K waits on all. A, R,
W, E0 and L wait on nothing else, so with room for more agents they can run together, provided only
one of A and W is in `render` at a time. Until E1 lands, nothing on the page calls `own.rs`, and the
browser build warns of unused code: leave the warnings be, they end with wave 3.

Every wave ends in a state that can ship: gates green, old charts unchanged. The session can stop
after any wave and what is done is worth having.

### What to give a lane's agent

It knows nothing but what the brief says. Give it:

1. The goal, in two sentences, and the suggestions it covers, by their numbers here.
2. This file's absolute path in the main checkout (T14), and which sections to read: 3 to 6, its
   lane, 11.
3. What it owns and what it must not touch, from the table.
4. The field names it adds, from section 8.
5. Its gates: G1, G2, its own gallery, G4 where it takes free input.
6. Where to keep notes as it goes: a file outside every worktree, at a path the orchestrator gives.
   If a run is cut off, the notes are what is left of it.
7. What to send back: the branch and its commits, the fields added, the tests added, where its
   gallery is, what it left undone, and anything it found that this file has wrong.

## 10. Running the agents

- **Two at a time, never at the highest effort.** In December 2026, eight agents at the highest
  effort used up this account's whole five-hour limit before one had finished; two at a time, early
  in a session, each keeping notes, finished cleanly several times. That was observed, not laid down
  by the user: decision 4 asks. If the limit has room, the dependencies above say what can widen.
- **Plain subagents.** A Workflow only if the user asks for one in that session.
- **If the session runs in ponytail mode** (this user's sessions often do), it governs how each
  thing is built: the helpers of section 3 before new code, no abstraction nobody asked for. It does
  not decide whether to build what the user chose in decision 2: that was asked for.
- **A worktree for each lane** that writes code (`isolation: "worktree"`). Its first build is cold.
  Each lane commits to its own branch and pushes nothing.
- **Lanes check themselves without a browser:** `cargo test` and their gallery. Only the
  orchestrator serves the page, from the main checkout, after a merge. Two servers building at once
  have broken each other's builds here before.
- **Merge one lane at a time** into `customize`, the lane working in `render` first, and run G1 and
  G2 after each. Where both lanes added lines at one place (`choices()`, `APPEARANCE`, the feature
  list in `Cargo.toml`, the page's `<style>`), keep both. If a lane's merge changes an old chart,
  send it back to the agent that wrote it, which still has the context, sooner than mending it blind.
- **Review each wave with two fresh agents**, each on one lens, given the diff and not your opinion
  of it. One reads the code against sections 4 and 5. The other looks at pictures: the wave's
  galleries rendered to PNG and cut into tiles (section 12), and asks whether every frame still
  reads, whether anything overlaps, whether a mark is cut off at its edge. Reviewers change nothing;
  they report. On a short budget, E0's review can ride with wave 3's.
- **Show the user what is drawn** at the end of each wave: the gallery, or the page itself. Shapes
  and placements (the divisions of C2, where a badge sits in H3) are matters of taste, and cheaper
  to change before the next wave builds on them.
- **Tick section 14** as each step lands, so that a session cut short can be taken up by the next.

## 11. Gates

- **G1. Tests.** `cargo test`. On 2026-12-18: 11 passed, 2 ignored, about six seconds. Never fewer.
- **G2. Old charts unchanged.** `cargo test gallery -- --ignored` writes `target/gallery.html`,
  `target/gallery40k.html` and `target/examples/*.svg`. Two runs give the same bytes (checked), so
  compare them with the copies made at F1, by `diff -r`. Any difference a lane's brief did not
  announce is a fault.
- **G3. New drawings looked at.** Each lane's `target/own-<lane>.html`, as pictures, by an agent
  that did not draw them.
- **G4. Hostile input.** Each free-form field has its case in `hostile_input_stays_inert`: markup,
  quotes, control characters, `1e999`, `NaN`, a value far past its cap. Nothing but paths of finite
  numbers comes out.
- **G5. Round trip.** A chart that uses every new field comes back unchanged through
  `from_link(to_link(..))` and `unpack(pack(..))`, and in the browser through Save chart JSON and
  Open chart JSON, a reload of its link, and Save chart SVG and PNG.
- **G6. The page.** In Chrome and in Firefox: it loads with nothing in the console, in both modes;
  each example opens; the new controls do what they say; the picked unit can still be picked.
  `trunk build --release --public-url ./` succeeds.
- **G7. Links stay short.** Estimated today (zlib standing in for the app's own packer): Cinder
  Wardens, 53 units, about 3,300 characters packed; the twenty-unit examples about 1,950. Fifteen
  more fields left empty add about 170 to the first: a unit spells out every field, and the packer
  folds the repeats. So empty fields cost next to nothing, and no change to the link's format is
  needed. Devices are what will add length. By the same estimate, one drawn on the pad adds two
  thirds to five sixths of its own length the first time a chart shows it (about 250 characters for
  40 points, 500 for 100), and under ten for each further unit that wears the same one.

## 12. On this machine

Checked 2026-12-18. Windows 11; cargo 1.94, Trunk 0.22.0-beta.1, Node 22, Python 3.11 with Pillow.

- **Trunk needs `NO_COLOR=true`.** The machine sets `NO_COLOR=1`, which this Trunk rejects.
  PowerShell: `$env:NO_COLOR='true'; trunk build --release --public-url ./`. The launch
  configuration `trunk` in `.claude/launch.json` serves on port 8765 with it set.
- **One server.** If another session already holds port 8765, do not start a second beside it
  that shares `target/`.
- **Real browsers without installing anything.** Chrome is at
  `C:\Program Files\Google\Chrome\Application\chrome.exe`, Firefox at
  `C:\Program Files\Mozilla Firefox\firefox.exe`. A Node script with no packages drives Chrome over
  the DevTools protocol (`--headless=new --remote-debugging-port=<port> --user-data-dir=<throwaway>`)
  and Firefox over Marionette. Give each a throwaway profile and stop only the process the script
  started, by its id. Never stop `chrome.exe` or `firefox.exe` by name: the user's own are open.
- **A picture of an SVG in one call:**
  `chrome.exe --headless=new --hide-scrollbars --user-data-dir=<throwaway> --screenshot=<out.png> --window-size=<w>,<h> file:///<page.html>`,
  on a page that holds the SVG in an `<img>`. Pillow cuts the PNG into tiles small enough to read.
- **`fonts/` and `misc/` are the user's**, untracked, and stay so (T14).
- **A push to `main` deploys** through `.github/workflows/pages.yml`: tests, then the Trunk build,
  then GitHub Pages. Ask first, each time.
- The project's memory notes, if the session loads them, say more on each of these.

## 13. Set aside

Considered and left out, so that nobody proposes them afresh. Each can come back on the user's word.

- **Live inheritance of a look.** R2 says why not.
- **A unit drawn larger than the others.** The chart places marks by their own viewBoxes and
  `chart_keeps_its_marks_apart` expects each mark in a chart exactly as it is drawn alone; scaling
  one means scaling inside `render`.
- **Two icons laid over one another.** The fantasy icons are pictures, and two of them make mud. A
  device (H2) or slot text (W1) does what was wanted of it.
- **A say over the layout for each unit** (stack these, spread those). `stacked` and `BALANCE`
  decide from the tree alone, and several tests state the rule. It is a feature of its own, and not
  about a unit's look.
- **Shorter links by leaving out empty fields.** By the estimate of G7 it saves 4 to 5 per cent of
  a packed link. Not worth a second way of writing a link.
- **A pack of definitions kept once for the chart**, with units naming them by id. Repeated devices
  already pack to almost nothing, and R5 and R6 keep a user's own things between charts.
- **Web addresses for pictures.** Never: P1.

## 14. Progress

Tick as each lands, with the commit.

- [x] Decisions put to the user (section 7), and the answers written here. Asked 2026-12-18:
  1, pictures too; 2, waves 1 to 3, then wave 4, and lane L is not run; 3, one new small example in
  each mode, the present ones left as they are; 4, two agents at once. P1 is built in wave 3, its
  drawing by E1 and its page side by E2, both to the contract below, so that it costs no wave of its
  own. Examples carry no pictures.
- [x] Foundation F1 to F8: the commit "Foundation: hosts for every picker, a canvas ink that may
  borrow, the hex check shared, a fieldset for making a unit one's own". The G2 copies are in the
  orchestrating session's scratchpad, `baseline/`.

**Pictures (P1), as wave 3 builds them.** A picture is worn where a device is: the fields `emblem`,
`badge` and the look's `crestown` each hold a device path or a picture. A picture is
`data:image/png;base64,`, `data:image/jpeg;base64,` or `data:image/webp;base64,` and base64 letters
(`A-Z a-z 0-9 + /`, then at most two `=`), 65,536 characters at most in all; `symbol::picture` is the
one check. `render` and `decorate` draw it as one `<image>` with that `href` in the box the device
would fill, `preserveAspectRatio="xMidYMid meet"`, and anything else that starts with `data:` as
nothing, as an empty field. The page shrinks a picture on its way in to 160 pixels on its longest
side or less, and never writes one into the address: `save` writes `picture:` and 16 hex digits of
a hash in its place and keeps the picture in localStorage under `order-of-battle-picture-` and the
same digits, and opening a link turns each such reference found there back into its picture. One
not found stays a reference, which draws as nothing: the gap a stranger's link opens with. Units in
the page's memory, a JSON file and the key hold the picture itself. `tests::check` lets an `<image>`
through only as `render` writes one.

**The device engine's interface**, as E0 writes it in `src/own.rs` and E1 and E2 use it:
`MAX_POINTS` (150), `MAX_SUBPATHS` (12) and `MAX_LETTERS` (1200), the caps of H1;
`parse(d, w, h) -> (String, String)`, a device as a field holds it, read as H1 says and fitted with
its shape kept into a box `w` by `h` centred on (0, 0), as its closed subpaths, which are solid, and
its open ones, which are strokes, each a path that `Canvas::place` reads, and both empty when
nothing could be read (a picture, or a `picture:` reference, reads as nothing);
`import(d) -> Result<String, String>`, the `d` of an SVG path as other programs write it made a
device that fits a field, or a sentence saying why not; and
`trace(rgba, width, height) -> Result<String, String>`, a picture's pixels, four bytes each, row by
row, dark shapes on a light ground, traced into a device that fits a field, or why not. What
`import` and `trace` write uses whole numbers from 0 to 99, so that 150 points fit 1200 letters.
- [x] Wave 1: A Colours, merged in 9e8e4e1. C4 changes one chart of the fantasy gallery, as meant:
  the Throng in the Ranger's look wears its custom gold. The G2 copies were taken again after wave 1,
  and the first ones kept as `baseline-0/`.
- [x] Wave 1: R Reuse, merged in d3497a0 (R1 to R5, R7, R8; R6 rides with E2)
- [x] Wave 1 reviewed (code, pictures and the page): fixes in 48f3de9; shown to the user
- Learnt in wave 1, for the lanes after it: G1 counts 14 tests now. `Canvas.ink` is `&'a str` (T6 is
  solved by F3). `Page::json` takes the units it writes and returns an object; `pretty` writes it
  out. `fill` cuts a field from a link or a file to its `maxlength`, never below `MAX_TEXT`, and lets
  a picture through whole. `fill(&look, ..)` resets the look form and with it Max width and Max height,
  which belong to no form: whatever refills the look keeps them, as `walk` does. The id of a new
  element has a hyphen, which no field name has (T1). Trunk serving the main checkout rebuilds
  whenever a worktree under `.claude\` builds: serve with `--ignore .claude` while lanes run.
- Settled for W4 and H3: the motto and the deeds take the two rows under the right-hand labels; the
  badge takes a corner of the frame, or the rows below the motto and the deeds.
- [x] Wave 2: W Words, merged in 27fd9cf; its second round (with `wrap`, every label of a mark at one
  small size, the motto and the deeds too) in 499721d
- [x] Wave 2: E0 Device engine, merged in 82b7dd1
- [x] Wave 2 reviewed: W's pictures (the second round answers them); its code review rides with wave 3's
- [x] Wave 3: E2 Pad and import, with the page side of pictures and R6, merged in 7e9b745 (it ran
  beside W, as it shares no file with it)
- [x] Wave 3: E1 Devices on the mark, with the drawing side of pictures, merged in 222e4bc. The badge
  takes the rows under the motto and the deeds.
- [x] Wave 3 reviewed (code, pictures, the page): fixes in 8d28c00 and the second rounds of E2
  (2ef05a1: the pad takes up what its field holds; only `DEVICES` fields give a picture to storage)
  and E1 (fd89daf: the badge under the last row shown on the right; honours 18 clear of the size marks,
  a rune and a notch that do not point); shown to the user
- Learnt in waves 2 and 3: G1 counts 23 tests and takes about 40 s, most of it `layout_holds`. A pad's
  controls carry `form="own-pad"`, the id of something that is no form, which keeps them out of every
  form and out of `fill`'s reset (T12). `Canvas::device` draws every device and picture.
- [x] Wave 4: K, run as two lanes side by side: K1, the key and the checks (b17cb6c with its second
  round), and K2, the two new examples, the README and the page's words (f7ce88e); reviewed, with
  fixes in 1030eb8 and c2e3b5c
- [x] G5 and G6 in Chrome 159 and Firefox 162, headless, on a release build from `trunk build
  --release --public-url ./`: 58 checks each, all passing, nothing from the app in either console
- [x] Optional lanes, as the user decided: P built in wave 3; L not run
- [x] The user asked about merging to `main` and pushing (2026-12-19)
- At the end: G1 counts 26 tests and 6 ignored, about 40 s. T9's widths gain the Muster of Emberdeep,
  4373, and Halvardine 61st Rifles, 3673.
