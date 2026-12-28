# Family tree: design spec for a multi-agent build

Written 2026-12-25 against commit `0ddae5b` on `main`. File names, function names, line numbers and counts are from that commit.

Built on 2026-12-25, on the branch `family-tree`. This is the design and the work plan it was built from. Section 14 lists what was built differently. Where it and another section disagree, section 14 is right.

## The request

> Create a document called `family_tree.md` which exist as a totally separate option / mode. As the name implies, it will be used to create a hierarchy of individuals ONLY, such as a Dwarf clan, Empire nobility, Rogue Trader Dynasty, etc. It should have the option for 40k and Warhammer fantasy presets, as well as a totally free-form creative mode so users do not feel constrained. It should have color coding and icons similar to the ORBAT generator, but far less extensive. Create the markdown which contains the specs for a future Claude Code session that will use multiple agents. Keep in mind it should be modular, and have the opportunity for multiple expansions for unforeseen use-cases such as chains of command in a military as another example. This document is the design spec, not the code itself.

## How to read this

| Sections | What they are | How far to trust them |
| --- | --- | --- |
| 1, 2 | The goal, and what the app has today | Read in the code or measured on this machine (section 12) |
| 3 | The design | Built, but for the differences in section 14 |
| 4 | How the parts are kept apart, and where later uses plug in | Built, but for 4.5, which is for later |
| 5 | Decisions for the user | 5.1 and 5.2 were decided by the user, the others taken as recommended |
| 6 to 11 | For the session that builds it: rules, traps, plan, agents, gates, this machine | From the code and from the earlier multi-agent builds of this app |
| 12, 13 | What was measured for this spec, and the checklist | |
| 14 | What was built differently | |

Words used here:

- **Unit chart**: what the Fantasy and Warhammer 40,000 tabs make today.
- **Tree**: what the new tab makes. **Person**: one entry of a tree.
- **Preset**: one of the three sets of options inside the new tab. In code a preset is a `Pack`, because `src/presets.rs` and the folder `presets/` already mean the example charts.
- **Editor**: the pair of forms a tab works with. Today there is one, the unit editor. This adds the tree editor.
- **Lead**: the session that runs the agents.

## The short version

- A fourth tab, **Family tree**. A tree holds persons and nothing else.
- Inside the tab there are three presets: **Warhammer Fantasy**, **Warhammer 40,000** and **Free-form**. A preset is one table: which frames and icons are offered, and what the ties, marks and captions are called. All three run on the same code.
- The tree editor is separate where it matters: separate forms (19 fields for a person, where a unit has 56), a separate kind of file, a separate renderer (`src/lineage.rs`) and the presets' tables (`src/packs.rs`). The unit editor's forms, links, files and pictures do not change.
- It shares what already works: the page, links and files, undo, export, drag and drop, the drawing pad, the themes, the letterings and the layout function.
- Colour coding is by a group name typed on each person (a house, a clan, a dynasty). The tree picks a colour for each group, or the user picks one. Icons are about 30 per preset, taken by id from the icons the app already has.
- A later use, such as a military chain of command, is one more preset table. Section 4.5 lists what else can be added and where.
- The build is a foundation done by the lead alone, then five lanes in three waves, two agents at a time.
- The two decisions the build waited for are made: the second tab becomes "40K", so that a fourth fits the app bar (5.1), and partners are persons on the tree (5.2).

## 1. The goal

Done means all of this is true:

1. The app bar has a tab **Family tree**. It opens an empty tree with one person.
2. A user can add children, siblings and partners, move and delete them, undo and redo, and drag a person onto another, with the same buttons and gestures as on a unit chart.
3. Each person shows a frame, an icon or a picture, a name, a title, dates and a note, and can be marked as head, heir or regent, and as deceased, disowned or uncertain.
4. Persons of one group have one colour, and the key under the tree names the groups, the lines and the marks that the tree uses.
5. The three presets can be chosen in the tab. The Free-form preset has neutral wording, and the names of its lines and marks can be typed by the user.
6. A tree is kept in the page address as the user works, can be copied as a link, saved as a file, opened again, and exported as SVG and PNG.
7. Every unit chart made before this change opens and draws exactly as before. Their links and files are read the same way.
8. A new preset can be added by writing one table, with no change to the page or the renderer.
9. `cargo test` passes, the release build passes, and the gates of section 10 pass.

Not part of the goal: anything in 4.5.

## 2. What the app has today

Order of Battle is one page: `index.html` (458 lines), `style.css` (473) and Rust compiled to WebAssembly with Trunk. There is no JavaScript file and no framework. `src/main.rs` (2,323 lines) is the page, `src/symbol.rs` (5,901) the renderer, `src/art.rs` and `src/imperial.rs` the artwork and tables of the two modes, `src/own.rs` the drawing pad's format, `src/presets.rs` the example charts and the tests that hold the page to the code, `src/typefaces.rs` the letter outlines (generated).

### 2.1 Facts the design rests on

1. **The mode is read once.** `index.html:25` is `<body onhashchange="location.reload()">`. `Page::open` (`src/main.rs:978`) reads `mode` from the address and nothing reads it again. A tab is a link in `<nav class="modes">` (`index.html:33`): `data-mode=""` for Fantasy, `"40k"`, `"opposition"`.
2. **The two forms are the schema.** `<form id="look">` (`index.html:90`) holds the chart's 19 settings, among them a hidden `mode`. `<form id="mark">` (`index.html:299`) holds the 54 fields of one unit. The chart is `Page.units` (`src/main.rs:109`): a list of (depth, the form's query string), each unit ahead of the units under it. A new named control in a form is kept, linked, undone and written to files with no other code: `query`, `fill`, `object`, `fields` and `flatten` work on whatever the form holds.
3. **A unit reads a field from itself, else from the settings**: `reader` (`src/main.rs:891`).
4. **Links.** `symbol::to_link` and `from_link` (`src/symbol.rs:3109`, `3117`) write and read the list. `lean` (`3219`) leaves out every field that is as the forms start: blank ones, and those in the list `STARTS` (`3211`). `pack` and `unpack` shrink the link. `stow` and `unstow` keep pictures in the browser's storage, for the fields named in `symbol::DEVICES` (`emblem`, `badge`, `crestown`).
5. **Files.** `Page::json` (`src/main.rs:1924`) writes `{ "mode", "look", "unit" }`, each unit holding those under it as `"subordinates"`. `Page::link` (`1947`) reads one. A key that the form has no field for is dropped (`fields`, `705`).
6. **The renderer is string work, tested without a browser.** `symbol::chart` (`src/symbol.rs:2747`) takes the list and returns the SVG, its size and one box for each unit. `Page::lay` (`src/main.rs:1278`) puts a target over each box.
7. **Tables by mode.** `symbol::kit(mode)` (`src/symbol.rs:228`) gives the tables of a mode: `"40k"` is one, anything else the other. `symbol::choices(mode)` (`294`) lists every pick-one field with its options, and `Page::open` fills a `<select name=…>` or an element with that id for each (`src/main.rs:1018`).
8. **Artwork is straight lines.** 26 fantasy frames (`art::FRAMES`), 17 service frames and 4 plain shapes for 40k (`imperial::SERVICES`, `imperial::APP6`), 927 and 870 icons (`art::ICONS`, `imperial::ICONS`). Three icon ids are in both tables: `engineer`, `hero`, `priest`. The frame id `chaos` is in both frame tables. 7 themes for fantasy (`symbol::LOOKS`) and 14 for 40k (`imperial::STYLES`), each with a paper, an ink, a line colour and four tones in three shades.
9. **The mode is tested as one of two in nine places** of `src/main.rs`: lines 990, 1140, 1461, 1940, 1958, 1997, 2061, 2112 and 2179. The message at line 2077 names "the fantasy mode" or "the Warhammer 40,000 mode" the same way. Today a link or file with any other mode is read as a fantasy unit chart.
10. **Tests.** `cargo test` on `0ddae5b`: 56 passed, 0 failed, 6 ignored (the six galleries). The tests of `src/presets.rs` read `index.html` as text (`form`, line 150): `examples_open_whole`, `every_choice_has_a_host`, `links_leave_out_only_what_the_forms_start_with`, `every_hook_is_on_the_page`.
11. **Publishing.** A push to `main` runs `.github/workflows/pages.yml`: the tests, the release build, a headless Chrome that waits for `data-ready` on `<body>`, then the public site is replaced.

### 2.2 Already here: use it before writing anything new

| Need | Use | Where |
| --- | --- | --- |
| Places for a tree of boxes, side by side or in columns | `layout` | `src/symbol.rs:1282` |
| A line in a pattern: solid, dashed, dotted, chain, double, barbed | `wire` | `src/symbol.rs:1449` |
| Title, crest, motto, border and seal round a chart | `decorate` | `src/symbol.rs:1486` |
| Lettering drawn as outlines, centred or to one side, broken onto two lines | `Canvas::text`, `Canvas::label`, `set`, `hand`, `halve` | `src/symbol.rs:682`, `485`, `266`, `2417` |
| An icon, a drawing from the pad or a picture inside a frame | `Canvas::art`, `Canvas::device` | `src/symbol.rs:736`, `749` |
| The fill and the ink of a frame in a theme | `colours`, `style` | `src/symbol.rs:851`, `237` |
| A grid of pictures and words for the key, and where the key stands | the first half of `key`, and `place` | `src/symbol.rs:2616`, `2731` |
| Whether two colours can be told apart | `contrast`, `hues_differ` | `src/symbol.rs:2369`, `2383` |
| Names typed as `id=Label, id=Label` in one field | `sizename` | `src/symbol.rs:451` |
| The shape of the list: who is over whom, add, delete, move | `over`, `branch`, `under`, `edit`, `assign`, `Spot`, `neighbour`, `spots`, `aim` | `src/symbol.rs:1244` to `3081` |
| The SVG document, the paper under it, the export size | `document`, `dress`, `scale`, `viewbox` | `src/symbol.rs:1214`, `1391`, `1222`, `1381` |
| Safe text, colours and pictures from a link | `esc`, `hex`, `picture`, `MAX_TEXT` | `src/symbol.rs:371`, `378`, `400`, `22` |
| A form to fields and back, files, links | `query`, `fill`, `object`, `fields`, `flatten`, `Page::json`, `Page::link` | `src/main.rs:684` to `1947` |
| Undo and redo, saving to the address | `Page::record`, `walk`, `later`, `save`, `address` | `src/main.rs:2137` to `2252` |
| Drag and drop, Move left and right | `Page::grab`, `aimed`, `drop_on`, `beside` | `src/main.rs:1386` to `1514` |
| The drawing pad and pictures | `Page::aim`, `put`, `take_up`, `src/own.rs` | `src/main.rs:1672` |
| Suggestions under a text field | `suggest` | `src/main.rs:778` |
| A message to the user | `Page::say` | `src/main.rs:1750` |
| Test helpers | `check`, `paths`, `painted`, `dice`, `stand_clear` in `symbol::tests`; `form`, `fields`, `flatten` in `presets::tests` | `src/symbol.rs:3266`, `src/presets.rs:150` |

Most of the functions of `src/symbol.rs` in this table are private today. The foundation makes them `pub(crate)` (8.1, step 5).

## 3. The design

### 3.1 The tab and the three presets

A fourth link in `nav.modes`: `<a href="#mode=tree" data-mode="tree">Family tree</a>`.

The mode names the preset as well:

| Mode in links and files | Preset | Draws with |
| --- | --- | --- |
| `tree` | Warhammer Fantasy | the themes, letterings, crests, frames and icons of the Fantasy tab |
| `tree-40k` | Warhammer 40,000 | those of the Warhammer 40,000 tab |
| `tree-free` | Free-form | the Fantasy tab's themes, letterings and crests, plain frames, and icons of both tabs |

- It is one field on purpose. Everything that keeps the mode today (the head of the link, the file, New chart, undo) then keeps the preset with no new code.
- Inside the tab, the three presets are links at the start of the settings strip. Choosing another preset starts a new tree, as choosing another tab starts a new chart: a list cannot show an icon that the other preset does not offer (trap 7.3). The address of the tree that was open stays in the browser's history.
- `Page::open` sets `data-tree` on `<html>`, as it sets `data-opposed` today (`src/main.rs:994`). `tree-40k` also gets `class="grim"`, so the page looks as it does on the Warhammer 40,000 tab.
- These ids are in links and files from the first day and never change afterwards. Only labels may change.

What the tab shares with the unit editor, and what it has alone:

| Shared, unchanged | Belongs to the tree editor alone |
| --- | --- |
| App bar, toolbar, sheet, messages, Help panel | The two forms: tree settings and person |
| Link, packed link, pictures in storage | The mode values `tree`, `tree-40k`, `tree-free` |
| File format (`mode`, `look`, `unit`, `subordinates`) | The fields `role`, `dates`, `rank`, `tie`, `group`, `keynames` |
| Undo, redo, save to the address, export | The renderer `src/lineage.rs` and the tables `src/packs.rs` |
| Drag and drop, Move left and right, the Placed under list | The Add partner button |
| Drawing pad, themes, letterings, crests, `layout` | Example trees |

Hidden on the tab, because they are about units: Add individual, Duplicate, the Style buttons, the Library, Start from a template, the views, the Opposition tab's table.

### 3.2 What a tree is

- The same list a unit chart keeps: each person as a depth and the form's fields, ahead of those under them. Up to 500 persons (`symbol::MAX_UNITS`). There may be several top persons.
- Every entry is a person. Nothing else can be put on a tree.
- Each person has a field `tie`: how the person is joined to the person above them in the list. A tie is drawn **below** (a child, a retainer) or **beside** (a spouse).
- A person joined beside is a **partner**. The persons under a partner are the children of that couple. The persons directly under a person, and joined below, have no second parent on the tree.

```
depth  person   tie        reads as
0      Aldo
1        Berta  spouse     partner of Aldo
2          Cuno            child of Aldo and Berta
2          Dora adopted    adopted by Aldo and Berta
1        Egon   natural    child of Aldo alone
1        Falk   sworn      retainer of Aldo
```

- No person refers to another by name or number. Who belongs to whom is the order of the list and nothing else, so a move, a delete or an undo cannot leave a reference behind. The unit chart's "Attached to" field names units, and that took three review rounds to make safe.
- Limits of this first version: a partner has no partners, a partner's parents are not shown, a person is on the tree once, and two persons already on the tree cannot be joined by a second line. Section 4.5 says where each would be added.

### 3.3 A person's fields

The person form has 19 named fields. Five names are new. The others are names the unit form uses for the same thing, so the code that reads them by name works as it is (the picture fields, the name in messages, collapse, the export size).

| Field | Control | Caption | Name also in the unit form |
| --- | --- | --- | --- |
| `name` | text, 48 | Name | yes |
| `role` | text, 48 | Title or office | new |
| `dates` | text, 32 | Dates | new |
| `notes` | text, 48 | Notes | yes |
| `folk` | tiles | Frame | yes |
| `icon` | tiles, the first is None | Icon | yes |
| `emblem` | text, 1200, written by the pad | Custom icon | yes |
| `emblemname` | text, 24 | Icon name (shown in the key) | yes |
| `image` | text, hidden, written by the script | none (Choose image… and Remove image in the Image section) | yes |
| `imageonly` | checkbox | Replace the symbol and labels with the image | yes |
| `status` | list, the first is Living with a blank value | Status | yes, with other values |
| `rank` | list, the first is None with a blank value | Mark above the frame | new |
| `tie` | list, the first is Child with a blank value | Joined to the person above as | new |
| `group` | text, 32, with suggestions | House or clan (the caption is the preset's) | new |
| `fill` | list: By group (blank), Custom colour (`custom`) | Colour | yes, with other values |
| `colour` | colour well, starts at `#c9a227` | Custom colour | yes |
| `layout` | list: Same as the tree (blank), Side by side, In a column | Children | yes |
| `collapsed` | tick box | Collapse (hide the persons below) | yes |
| `scale` | number, starts at 100 | Export size (%) | yes |

Rules for these fields:

- Every list starts with a blank value, written in the page. A link then leaves the field out and `STARTS` needs no new entry (trap 7.5).
- `colour` starts at `#c9a227`, the value `STARTS` already has.
- `dates` is free text. It is not read as a date: "2302 to 2379 IC", "M41.201", "third age" are all fine.
- `folk` is written in every link, as for a unit.
- A name not in the form is not a field: no `standing`, `size`, `stack`, `relation`, `attachedto`, `count` or any other unit field can be set on a person, by the page or by a link.

### 3.4 Ties

One table in `lineage.rs`, the same for every preset. A preset says which of them it offers and what it calls them.

| Id | Line | Drawn | Warhammer Fantasy | Warhammer 40,000 | Free-form |
| --- | --- | --- | --- | --- | --- |
| blank, `child` in the key's names | solid | below | Child | Child | Solid line |
| `adopted` | dashed | below | Adopted or fostered child | Adopted child | Dashed line |
| `natural` | dotted | below | Illegitimate child | Illegitimate child | Dotted line |
| `sworn` | chain | below | Retainer or vassal | Retainer or sworn servant | Dash-dot line |
| `successor` | barbed | below | Successor, not by blood | Successor, not by blood | Line with crosses |
| `spouse` | double | beside | Spouse | Spouse | Double line, beside |
| `consort` | dashed | beside | Betrothed or consort | Consort | Dashed line, beside |

- The lines are the patterns of `symbol::wire`. The tree's theme gives their colour (`Style.line`) and not their pattern: on a unit chart a theme may draw every line double or dashed, and on a tree that would read as a marriage or an adoption.
- The tree's setting **Names in the key** (`keynames`) renames ties and marks for one tree, written as the unit chart's Echelon names are: `child=Reports to, adopted=Seconded to, head=Commanding officer`. This is what makes the Free-form preset free, and it is how a chain of command can be drawn today without a new preset.

### 3.5 The card

One function draws a person. It is built from the parts the unit symbol is built from (2.2), and not by calling `symbol::render`: a unit symbol writes its labels in rows left and right of the frame (`src/symbol.rs:1168`), and a row of persons drawn that way is far too wide. A card writes them under the frame.

| Part | What is drawn |
| --- | --- |
| Frame | The outline `folk` names, from the preset's list, filled and inked as 3.6 says |
| Inside the frame | The `emblem` if it draws anything (a drawing from the pad, or a picture), else the `icon`, else nothing |
| Status | Deceased: one slash across the frame, as pedigree charts mark it. Disowned or exiled: crossed out. Uncertain or legendary: a dashed outline. These are the three marks the unit symbol has for a status (`src/symbol.rs:971`, `1157`) |
| Mark above the frame | `rank`: one of three small marks, centred over the frame, each told from the others without colour |
| Labels | Under the frame, centred: the name first and largest, then `role`, `dates`, `notes`. Each is one line, or two where it is wider than `WRAP` (160), broken as `Canvas::label` breaks it |

- Marks (`lineage::RANKS`): `head`, `heir`, `regent`. Statuses (`lineage::STATUSES`): blank for living, `deceased`, `exiled`, `uncertain`.
- Every text from a link is cut to `MAX_TEXT` letters before it is drawn (trap 7.9).
- The sizes are starting values. Lane A draws a gallery, and the user looks at it before wave 2 (5.6).

### 3.6 Groups and colour

- A person's `group` is a name: a house, a clan, a dynasty. The field suggests the groups the tree already has. A new child or sibling starts with the group of the person it was added from. A new partner starts with none.
- The tree gives every group a colour. Groups are counted in the order the list first names them, without regard to capitals.
- **Automatic colours**: the theme's four tones in three shades, twelve in all, as the unit symbol draws an affiliation with a light, medium or dark fill (`symbol::colours`). The first four groups get the four tones in the light shade, the next four the medium, the next four the dark.
- **A custom colour**: set Colour to Custom colour on any person of the group and pick one. The whole group takes it. If several persons of a group have one, the first in the list counts and the tree lists the others as an issue (3.13).
- A person with no group has no fill and is drawn in the theme's ink. With a custom colour, that person alone takes it.
- In a theme that draws outlines only (`Style.outline`), the group's colour is the colour of the frame's outline, as it is for a unit.
- The key lists every group with its colour.
- Left out on purpose: a second colour, livery, hatching, a colour for the icon, outline weights, a lettering per person. The unit form has all of these (`symbol::APPEARANCE`), and the request asks for far less.

### 3.7 The presets' tables

A preset is one `Pack` (4.3). The lists below are starting values, and the lists as built are in `src/packs.rs`. Every id was checked to exist at `0ddae5b`. Lane B draws the tiles, settles the lists and writes the labels, which name a person and not a unit ("Slayer", not "Slayers"). The user reviews them (5.6).

| | Warhammer Fantasy (`tree`) | Warhammer 40,000 (`tree-40k`) | Free-form (`tree-free`) |
| --- | --- | --- | --- |
| Group caption | House or clan | House or dynasty | Group |
| Marks | Head of the house or clan, Heir, Regent | Head of the house or dynasty, Heir, Regent | First mark, Second mark, Third mark |
| Frames | `dwarf`, `manling`, `highelf`, `woodelf`, `darkelf`, `halfling`, `orc`, `ogre`, `skaven`, `undead`, `chaos`, `other` | `friend` (as "Imperial house"), `navy`, `guard`, `mechanicus`, `ministorum`, `sororitas`, `astartes`, `inquisition`, `telepathica`, `xenos`, `chaos` | `friend`, `hostile`, `neutral`, `unknown`, named by shape (rectangle, diamond, square, quatrefoil), and a few fantasy frames whose shape is plain, named by shape |
| Themes, letterings, crests | all of the Fantasy tab | all of the Warhammer 40,000 tab | all of the Fantasy tab |

Icons, by id:

- **Warhammer Fantasy**, from `art::ICONS`: `lord`, `highking`, `thane`, `wf-prince-of-ulthuan`, `wf-noble-of-ulthuan`, `wf-bretonnian-duke`, `wf-empire-captain`, `hero`, `officers`, `wizard`, `priest`, `wf-warrior-priest-of-sigmar`, `wf-damsel-of-the-lady`, `runelord`, `smith`, `engineer`, `guildmaster`, `brewmaster`, `slayers`, `ancestors`, `herald`, `wf-seneschal`, `paymaster`, `wf-witch-hunter`, `wf-lord-magistrate`, `wf-elder-of-the-moot`, `wf-vampire-lord`, `wf-master-necromancer`, `wf-tomb-king`, `wf-orc-warboss`, `wf-chaos-lord`, `wf-grey-seer`, `assassins`.
- **Warhammer 40,000**, from `imperial::ICONS`: `w40-rogue-trader`, `w40-planetary-governor`, `w40-high-lords-of-terra`, `aquila`, `command`, `hero`, `w40-officer-of-the-fleet`, `w40-chartist-captains`, `w40-navis-nobilite`, `astropath`, `psyker`, `w40-inquisitorial-rosette`, `w40-interrogators`, `w40-arbites-judges`, `commissar`, `priest`, `w40-canoness`, `w40-famulous`, `w40-tech-priest-dominus`, `scribe`, `w40-chapter-master`, `w40-company-captain`, `w40-shield-captain`, `w40-knight-paladin`, `w40-household-troops`, `w40-chaos-lord`, `w40-farseer`, `w40-archon`, `w40-warboss`, `w40-overlord`.
- **Free-form**: about 30 from both tables whose picture reads without Warhammer (a crown, a sword, a staff, a book, a skull, an eagle), named for what the picture shows. Anything else is a drawing from the pad or a picture.

An icon id is looked up in the tables of the preset's tab first, then in the other tab's. So `hero` in a Free-form tree is the fantasy one. The same goes for frames, with `imperial::APP6` between the two.

### 3.8 Layout

1. **Blocks.** A person and their partners are one block, drawn in one row. The person is in the middle. The first partner stands on the right, the second on the left, the third on the right again, and so on outward. Each partner is joined to its neighbour toward the middle by the line of its tie. Where a person has more than one partner, each of these lines carries its number, 1, 2, 3 in the order of the list. This is how printed pedigrees show more than one marriage.
2. **The tree of blocks goes to `symbol::layout` as it is.** Each block is one box. A partner does not start a row: the children of a couple are one row below the block, like the children of the person alone. `layout` puts a box's middle at x = 100 of its drawing, so a block is drawn with x = 100 midway between the outermost points its lines to children start from.
3. **Lines to children.** The children of a couple hang from the middle of the line between the two. The children of the person alone hang from the foot of the person's frame. Under a block they stand in the order of those points from left to right, each couple's children together. The line of each group turns at a different level, the outermost groups highest and the group nearest the middle lowest. Drawn so, no line crosses a line of another group. Where the clear ground between two rows (`DROP`, 60) has no room for all the levels of a block, the block's box is made taller by what is missing.
4. **Columns.** With Children set to In a column, on a person or for the whole tree, the children hang one under another on a line down their left, as in the vertical layout of a unit chart. This is done only where the children under a block are one group. A person with children from more than one partner, or with and without a partner, has them side by side, and the form says so under the field.
5. **Collapse.** A collapsed person is drawn with their partners and without the persons below. The target says how many persons are hidden.
6. **What cannot be drawn.** A partner at the top of the tree is drawn as a top person. A partner under a partner is drawn as a child. Both are listed as issues (3.13). Nothing is ever left off the tree.
7. **Several top persons** stand side by side, `APART` (120) from each other.

A card will be about 170 wide (its labels break at 160) and 40 from the next. Some 20 persons side by side then reach 4,512 (`ROOM` × 4 in `src/presets.rs`): the widest chart that a window 1,220 wide shows whole at the smallest size the page draws. Wider trees scroll. Columns and Collapse are how a large tree is kept readable.

### 3.9 The tree's settings

The settings form has 10 named fields. All but one are names the unit chart's settings use for the same thing, so `style`, `hand`, `decorate`, `dress` and `scale` read them as they are.

| Field | Control | Caption |
| --- | --- | --- |
| `mode` | hidden | |
| `style` | list | Theme |
| `title` | text, 48 | Title |
| `flow` | list: Side by side (blank), In a column | Layout |
| `lettering` | list, the first is Default | Lettering |
| `crest` | list, the first is Default | Crest |
| `crestown` | text, 1200, written by the pad | Custom crest |
| `footer` | text, 48 | Motto |
| `legend` | tick box, ticked | Show key |
| `keynames` | text, 120 | Names in the key (new) |

Max width and Max height (`#wide`, `#tall`) are there too. They have no name and are in no link, as today. The border and the seal are the theme's.

### 3.10 The page

**The forms.** `index.html` gets a `<template id="tree-forms">` that holds the tree's two forms, with the ids `look` and `mark`. In a tree mode, the first thing `Page::open` does is put each in the place of the unit form with the same id. From then on the page has one `#look` and one `#mark`, as all the code expects.

- A template's content is not part of the page, so the unit editor's page is the page it is today, and the same id in both is valid.
- Hiding the unit form's fields would not do: a named control inside a form is part of every chart (trap 7.4).
- The tree's `#mark` holds a second copy of the pad's markup, with two choices in "Use the drawing as": the person's icon (`emblem`) and the tree's crest (`crestown`).

**Toolbar.**

| Button | On the tab | Does |
| --- | --- | --- |
| `add` | Add child | Adds a person under the selected one. If the selected person has partners, the child goes under the last of them, as a child of that couple |
| `sibling` | Add sibling | Adds a person beside the selected one, under the same person or couple. Dimmed for a partner |
| `partner`, new | Add partner | Adds a partner to the selected person. Dimmed for a partner |
| `left`, `right` | Move left, Move right | Changes places with the nearest sibling of the same kind: a child with a child, a partner with a partner |
| `cut` | Delete | Deletes the person and everyone under them. Undo brings them back |
| `undo`, `redo` | Undo, Redo | As today |

- A new person is blank but for the frame, and the group as 3.6 says (`lineage::fresh`). On a unit chart a new unit is a copy of the selected one. On a tree that would copy a name and dates.
- **Placed under** (`#parent`, as on the unit form) lists every person. Choosing a partner makes the person a child of that couple. Choosing None makes a top person.
- **Drag and drop** works as on a unit chart: on a person to go under them, on a partner to become a child of that couple, left or right of a person to stand before or after them.
- To make a child of the person alone where the person has partners: choose the person in Placed under, or drag the child onto the person.

**Other parts.**

- The preview beside the form shows the selected person's card as the tree draws it, with the group's colour.
- The Examples menu lists the example trees of the preset.
- Help gets a section for the tab. The sections about units are hidden there.
- Each person's target is read out as the person in words, then "generation 3" or "partner of Aldo".
- Wording: plain application words and the standard terms of genealogy. The rules of section 6 apply to every text a user reads.

### 3.11 Links and files

- **Link**: the format of today. `mode=tree-40k` at its head, then the settings, then the first person's fields, then every other person as `&sub=<depth>&` and their fields.
- **File**: the format of today, `{ "mode": "tree-40k", "look": { … }, "unit": { … } }`, each person holding those under them as `"subordinates"` (5.5).
- **A file of the other editor is turned away with a message that names the tab**: "This file is a family tree. Open it on the Family tree tab." and "This file is an order of battle chart. Open it on the Fantasy or 40K tab." The page cannot do better: it reads a file through the forms it has (trap 7.8).
- A tree file of another preset opens in that preset, as a 40k chart opens from the Fantasy tab today.
- A branch file is added only to a tree of the same preset.
- Pictures are kept as today: `emblem` and `crestown` are in `symbol::DEVICES`.
- Limits as today: 500 persons, 48 letters drawn of any text, `LONGEST` for a link.

### 3.12 The key

Under the tree, where the unit chart's key stands (`symbol::place`). It shows only what the tree uses, each thing once, in this order: groups with their colours, ties, marks, statuses, frames, icons. The names of ties and marks are those of Names in the key where the user gave any, else the preset's. It has no strength table.

### 3.13 Issues listed under the tree

In `#checks`, as on a unit chart, each one sentence that names the person:

- A partner at the top of the tree, or a partner under a partner (3.8).
- A group with more than one custom colour.
- Two groups with the same automatic colour: more groups than the theme has colours, or a theme in black and white.
- A custom colour too faint for the icon on it, under 3 to 1, judged as `symbol::faint` judges a unit's.
- In Names in the key, an id that is no tie and no mark.

## 4. Modules and room to grow

### 4.1 Files

| File | Holds | Change |
| --- | --- | --- |
| `src/packs.rs` | `Pack`, the three presets, `pack(mode)` | new |
| `src/lineage.rs` | All that a tree draws and checks. String work, tested without a browser | new |
| `src/main.rs` | One field `tree: Option<&'static Pack>`, the swap of the forms, a branch at each place of 4.4 | by the lead only |
| `src/symbol.rs` | The parts of 2.2 made `pub(crate)`, `kit` reading a tree's tab, the key's grid as a function | by the lead only |
| `index.html` | The tab, `<template id="tree-forms">`, the Add partner button, the classes `unit-only` and `tree-only`, Help | changed |
| `style.css` | Rules for `html[data-tree]` | changed |
| `src/presets.rs` | Example trees in `PRESETS`. The page tests run for both editors | changed |
| `presets/*.json` | Example trees | new |
| `README.md` | A section on the tab and on a tree's file | changed |

### 4.2 The interface of `lineage.rs`

These are all the functions the page calls. The foundation writes each in its simplest working form, and the lanes fill them in without touching `src/main.rs`. `Unit` is `symbol::Unit`.

```rust
/// Every pick-one field of the tree's two forms with its options, as `symbol::choices` gives a unit's.
pub fn choices(mode: &str) -> Vec<(&'static str, Vec<(&'static str, &'static str)>)>;
/// One person alone, as a picture: the tiles of the pickers.
pub fn render(get: &dyn Fn(&str) -> String) -> String;
/// Person `i` as the tree draws them, with the colour of their group: the preview beside the form.
pub fn card(units: &[Unit], i: usize) -> String;
/// A person in words, and what the target of person `i` says after that: "generation 3", "partner of Aldo".
pub fn describe(get: &dyn Fn(&str) -> String) -> String;
pub fn seat(units: &[Unit], i: usize) -> String;
/// The tree in words: the title of its picture and the name of its files.
pub fn describe_chart(units: &[Unit]) -> String;
/// The tree without what its collapsed persons hide, and which persons each symbol represents, as `symbol::arrange`.
pub fn arrange<T>(units: &[Unit], with: impl FnOnce(&[Unit], &[Vec<usize>]) -> T) -> T;
/// The picture, its size and one box for each person, as `symbol::chart`.
pub fn chart(units: &[Unit]) -> (String, [f64; 2], Vec<[f64; 4]>);
/// The issues listed under the tree, as `symbol::checks`.
pub fn checks(units: &[Unit]) -> Vec<(String, Option<usize>)>;
/// Whether person `i` is drawn beside the person above.
pub fn partner(units: &[Unit], i: usize) -> bool;
/// The names of the tree's groups, each once: what the group field suggests.
pub fn groups(units: &[Unit]) -> Vec<String>;
/// The fields a new person starts with, added from the person with these `fields` by the button `what`.
pub fn fresh(fields: &str, what: &str) -> String;
```

### 4.3 A preset is one table

```rust
/// What one preset of the Family tree tab offers. Every id is one of a table that is already there.
pub struct Pack {
    /// The mode in links and files: "tree", "tree-40k", "tree-free". Never changed once published.
    pub mode: &'static str,
    /// What the page calls it: "Warhammer Fantasy".
    pub label: &'static str,
    /// The tab whose themes, letterings and crests it draws with, and whose tables are looked in first: "" or "40k".
    pub base: &'static str,
    /// (frame id, label). A new tree starts with the first.
    pub frames: &'static [(&'static str, &'static str)],
    /// (icon id, label for a person).
    pub icons: &'static [(&'static str, &'static str)],
    /// (id in `lineage::TIES`, label), in the order of the list.
    pub ties: &'static [(&'static str, &'static str)],
    /// (id in `lineage::RANKS`, label).
    pub ranks: &'static [(&'static str, &'static str)],
    /// (id of an element of the tree's forms, its text or its placeholder): the captions that differ by preset.
    pub words: &'static [(&'static str, &'static str)],
}

pub const PACKS: &[Pack] = &[/* tree, tree-40k, tree-free */];
/// The preset of a mode, or none for a mode that is no tree.
pub fn pack(mode: &str) -> Option<&'static Pack>;
```

A new preset is one more `Pack` in `PACKS`. The page builds the preset links, the lists and the tiles from the table, and tests check each table against the artwork and the page (10, G6). It needs no change to `index.html`, `src/main.rs` or `src/lineage.rs`, unless it brings a new kind of tie or mark.

No trait, no registry and no plugin system: three tables do not need one.

### 4.4 Where the page changes

All in `src/main.rs`, all by the lead in the foundation. Each is a branch on `self.tree`.

| Place | On a tree |
| --- | --- |
| `Page::open` (978) | Reads the mode first. Swaps the forms. Sets the tab, `data-tree`, the title and the preset's words. Fills the pickers from `lineage::choices` and the tiles with `lineage::render`. Skips the icon categories and the template's sizes. Builds the preset links |
| `main` (149) | Does not wire what the tree's page lacks: `relation`, `icon-category`, `icon-find`. Wires `partner` |
| `Page::pass` (1096) | Skips the icon category and Find |
| `Page::mark` (1180) | `lineage::card` for the preview, the name for the heading |
| `Page::chart` (1231) | `lineage::checks`, `lineage::arrange`, one view, suggestions for `group` |
| `Page::lay` (1278) | `lineage::chart`, `lineage::describe` and `lineage::seat` for the targets, no target is an individual |
| `Page::asks` (1507), `beside` (1514), `idle` (1533), `able` (1545) | Where a child goes, moves among the same kind, which buttons are dimmed, no strength hint, the wording of Placed under |
| `fresh` (749) | `lineage::fresh` |
| `Page::json` (1924), `link` (1947), `units_of` (1990), `take` (2044), `shelve` (2093), `examples` (2178) | The mode as it is, not one of two. A file of the other editor is turned away, and the message of `take` (2077) names the tab |

In `src/symbol.rs`: `kit` (228) takes the tables of a tree's `base`, so `style`, `paper`, `hand`, `decorate` and `dress` serve a tree unchanged.

### 4.5 Room to grow

None of this is built now. Each has one place to go.

| Later need | Where it goes | What it needs |
| --- | --- | --- |
| Another setting or use: a chain of command, a vampire bloodline, masters and apprentices, a Navigator house | A `Pack` in `src/packs.rs` | A table. No code |
| Another kind of tie | A row in `lineage::TIES` and a label in the presets | A pattern of `symbol::wire` that is still free, or a new one there |
| Another mark or status | A row in `lineage::RANKS` or `STATUSES` | A few strokes in the card |
| Other cards: a portrait card, a name plate, a small card for large trees | A setting `card`, read where the card is drawn | The card is one function |
| Other layouts: left to right, ancestors upward, a limit of generations | A setting, read where `lineage::chart` calls `layout` | `symbol::layout` draws top down only |
| A line between two persons already on the tree: cousins who marry, a second parent | A person field `id` and a field that names another person's id | Ids that never change. Never names |
| The same person twice, marked as one | The same `id` field | |
| Changing the preset of a tree | The link written again with another mode | An icon the new preset lacks falls back to None |
| A template: so many generations, so many children | `symbol::template` (2927) works on any levels | A panel, as the unit chart's |
| Hatching for black and white themes | `symbol::hatching` (650) | A field, and a row in the key |
| Saved persons and branches | The unit Library keeps by mode | The Library panel on the tab |
| Import and export of GEDCOM | The page, to and from the list | A reader that trusts nothing |
| A tree linked to a unit chart | Not planned | |

The file format helps here: a key the form has no field for is ignored, so a file written by a later version still opens in an older one.

### 4.6 What was questioned in the request

- **"Totally separate"** is read as: a separate tab, separate forms, a separate kind of file and a separate renderer. Not a second page, a second app or a second crate. The page, links, files, undo and export are shared, because a copy of them would be two things to keep working.
- **"Modular"** is read as: tables, and one module with twelve functions. A plugin system or a trait for three presets would be more to read and nothing more to use.
- **"Color coding and icons … far less extensive"** is read as: one colour per group and about 30 icons per preset, by id from the 1,797 the app has. No new icon is drawn.
- **Partners** cost the most of anything here: the block, the levels of the lines, the Add child rule. They are in because a family tree without spouses is not one. 5.2 has the cheaper choices.

## 5. Decisions for the user

The first choice of each is the recommendation.

### 5.1 The tab's label and the width of the app bar

**Decided by the user on 2026-12-25: choice 1, "40K".**

A fourth tab does not fit the bar as it is. Measured in headless Chrome with today's markup and stylesheet (section 12):

| Labels of the four tabs | Width the open bar needs | At 1350 px | At 761 and 768 px (folded bar) |
| --- | --- | --- | --- |
| Fantasy, Warhammer 40,000, Opposition (today) | 1316 | fits | fits |
| with Family tree added | 1403 | 33 too wide | 35 and 28 too wide: Help is pushed off the window |
| Fantasy, **40K**, Opposition, Family tree | 1313 | fits | fits |
| Fantasy, **40,000**, Opposition, Family tree | 1329 | fits | fits |

1. **Shorten the second tab to "40K"**, with the full name as its tooltip and for screen readers. The wordmark and the page title still say Warhammer 40,000.
2. Shorten it to "40,000".
3. Keep the labels and move the bar's breakpoints: the open bar from 1350 to about 1410 px, and one more for 761 to 799 px.
4. Keep the labels and show the tabs as a list on narrow windows.

### 5.2 Partners

**Decided by the user on 2026-12-25: choice 1, persons on the tree.**

1. **Partners are persons on the tree, drawn beside the person** (3.2, 3.8).
2. A line of text on the person's card ("m. Berta"). Far less to build. A partner then has no icon, no colour and no house, and children by different partners cannot be told apart.
3. None in the first version.

### 5.3 The preset the tab opens with

**Taken as recommended: choice 1.**

1. **Warhammer Fantasy**, as the app itself opens in Fantasy.
2. Free-form.
3. The preset of the tab the user came from.

### 5.4 Example trees

**Taken as recommended: choice 1.** The chain of command is a harbour rescue service. Three more trees were added after the build, at the user's request: a small, a medium and a large one.

1. **One small invented tree per preset**: a Dwarf clan, a Rogue Trader dynasty, a plain chain of command. Enough to show the tab and to test it.
2. Houses from the lore. Each needs the checks the unit examples got: names, dates and titles against sources.
3. None in the first version.

### 5.5 The keys of a tree's file

**Taken as recommended: choice 1.**

1. **The keys of a unit chart's file**, `unit` and `subordinates`. One format, no new reading code.
2. Separate keys for a tree, `person` and `under`. They read better in a file written by hand. They need the reader and the writer to know both.

### 5.6 The wording and the lists of 3.4 and 3.7

**The galleries were sent to the user during the build, which went on without waiting.** Labels can still change at any time. Ids can't once a link has them.

1. **Review them on lane A's and lane B's galleries**, before wave 2.
2. Review them now, in this file.

### 5.7 Agents at a time

**Two or three.**

1. **Two**, as in the builds of 2026-12-18 and 2026-12-24.
2. Three.

## 6. House rules

1. **Unit charts do not change.** Every picture the six gallery tests write is the same byte for byte before and after (G3).
2. **Every input is hostile.** A link or a file can hold anything. Text is escaped (`esc`), a colour is checked (`hex`), a number is finite and clamped, a picture is checked (`picture`), text is cut to `MAX_TEXT`.
3. **Nothing panics on a user's data.** The build has `panic = "abort"`: a panic is a dead page. No `unwrap` on anything that came from a link, a file or storage.
4. **Straight strokes only**: `M`, `L` and `Z`. Lettering is drawn as outlines. No `<text>`.
5. **No new dependency and no JavaScript file.** A feature of `web-sys` is not a new dependency.
6. **Nothing grows with each redraw.**
7. **Never run `cargo fmt`.** `src/typefaces.rs` is generated: do not edit it.
8. **Comments** are `///`, plain, and say what the code cannot. A shortcut with a known limit is marked `// shortcut: <the limit>, <when to do it properly>`.
9. **Wording**, for every text a user reads (the page, lists, hints, messages, the key, issues, file names, the README): plain application words and standard terms. Never "its own" or "their own". No label that explains itself after a colon.
10. **Ids never change** once they are in a link or a file. Labels may.
11. **The key names whatever the tree shows.**
12. **Git**: work on the branch `family-tree`. Stage files by name. Never push. Never commit `fonts/` or `misc/`. A push to `main` publishes the site: only the user does that.
13. **Tests come with the code**: every lane leaves tests for what it adds, and never weakens one that is there.

## 7. Traps

1. **One set of names for both forms of an editor.** The settings are taken off the head of a link by name (`Page::behead`, `src/main.rs:1319`). A name in both forms breaks links. Taken words: `sub`, `chart`, `mode`, `subordinates`, `attached`.
2. **A colour well is never empty.** Read its switch (`fill`), not the well.
3. **A list cannot hold a value it has no option for.** `fill` sets the form and `query` reads it back (`Page::pass`): an icon of another preset becomes the first option, silently. This is why a preset is fixed for a tree.
4. **A named control inside a form is part of every chart**, shown or hidden.
5. **`lean` and `STARTS`.** A link leaves out what the forms start with, from a written list. A list that starts with a value not in `STARTS` breaks the test and old links. Start every tree list blank. Extend `links_leave_out_only_what_the_forms_start_with` to the tree's forms and all three presets.
6. **Every pick-one table needs its control**, and every element the code looks up must be on the page: `Page::open` and `on` (`src/main.rs:792`) unwrap. The tree's page lacks some of the unit page's elements (4.4).
7. **The mode is tested as one of two** in nine places (2.1, fact 9). Each must be decided.
8. **A file is read through the forms the page has** (`fields`, `src/main.rs:705`). A tree file read on a unit tab would lose every field of a person.
9. **`maxlength` does not bind a link or a script.** Cap in the renderer.
10. **`1e999` and `NaN` parse as numbers.** Check `is_finite`.
11. **A value set by the page fires no `input` event.** `Page::put` shows what to do.
12. **`symbol::arrange` counts depth.** A partner is one deeper than the person, the couple's children two. Levels shown, stacking and the deployment view are wrong for a tree: the tree has `lineage::arrange`.
13. **Nothing can be dropped on a symbol marked `individual`** (`symbol::aim`, `src/symbol.rs:3081`). A partner must stay a drop target, so the tree marks none. Move left and right tell partners from children another way (4.4).
14. **`symbol::key` draws a strength table** after its grid, for every unit with units under it, and indexes `tallies` for each. A tree has no tallies: called as it is, it would index past the end. The foundation splits off its grid.
15. **`symbol::sizename` reads the field `sizenames`.** Hand it a reader that answers that name with `keynames`.
16. **`kit(mode)` takes anything but `"40k"` as fantasy.** Without the change of 4.4, a `tree-40k` tree would be drawn in a fantasy theme.
17. **Three icon ids and one frame id are in both tabs' tables.** The rule of 3.7 decides, and a test holds every preset to it.
18. **`presets` means examples** in the code and in the folder name. A preset of the tab is a `Pack`.
19. **`#tree` is the element the chart is drawn in, on every tab.** It has nothing to do with `mode=tree`.
20. **The page tests read `index.html` as text.** `form(id)` takes the first `<form id=…>`, and `every_hook_is_on_the_page` counts each id once in the file. With the template, each test must be given the page of one editor (8.1, step 6).
21. **Storage may be missing.** Every read and write of it already allows for that. Keep it so.
22. **Names are not ids.** Never tie one person to another by name (3.2).
23. **The first tile is the default**, and `folk` is written in every link.
24. **Headless Chrome will not make a window narrower than 512 px.** Phone widths need device emulation (11).

## 8. The plan

One branch, `family-tree`, from `main`. One pull request at the end, left for the user to merge. The decisions of section 5 that are still open are asked before the foundation starts.

### 8.1 Foundation: the lead alone, before any agent

It ends with a tree that can be made, saved and opened, drawn in the plainest way. After it, no lane needs `src/main.rs` or `src/symbol.rs`.

1. **Baseline.** `cargo test`. Run the six galleries (`cargo test gallery -- --ignored`) and keep a copy of what they write: `target/gallery.html`, `gallery40k.html`, `own-colours.html`, `own-words.html`, `own-heraldry.html`, `own-key.html` and the folder `target/examples/`.
2. **The mode as it is.** `Page` keeps the mode and `tree: Option<&'static Pack>`. The nine places of fact 9 compare the whole mode. `Page::link` writes any mode at the head of a link. `Page::json` writes it to the file. Files of the other editor are turned away (3.11). `symbol::kit` reads a tree's `base`.
3. **`src/packs.rs` and `src/lineage.rs`** with the interface of 4.2 and 4.3, each function in its simplest working form: three presets with two frames and two icons each, a card that is a frame and a name, a chart that is `layout` and solid lines.
4. **The forms.** `<template id="tree-forms">` with the two forms of 3.3 and 3.9, plain. The swap in `Page::open`: it needs the `web-sys` features `HtmlTemplateElement` and `DocumentFragment`, which `Cargo.toml` does not list yet. The branches of 4.4. The tab, as 5.1 was decided. The Add partner button. `unit-only` and `tree-only` on what one editor hides, and the rules for `html[data-tree]`.
5. **The drawing parts.** `pub(crate)` on the functions of 2.2 that lineage needs, and on `Canvas` and its fields. The grid of `key` as a function that draws no strength table. No picture of a unit chart may change (G3).
6. **The page tests for both editors.** A helper gives `index.html` as each editor has it: without the template, or with the template's forms in the place of the unit forms. `every_choice_has_a_host`, `links_leave_out_only_what_the_forms_start_with` and `every_hook_is_on_the_page` run on both, the last with the list of ids each page needs. `every_hook_is_on_the_page` expects one link for the mode `tree`.
7. **Check, then commit.** G1 to G5. By hand in a browser: each of the three tree modes opens, a person can be added, named, saved to a file, opened again and exported, and a unit chart still works.

### 8.2 Waves and lanes

Two agents at a time. A lane owns its files: no other lane edits them.

| Wave | Lane | Owns | Delivers |
| --- | --- | --- | --- |
| 1 | **A. Renderer** | `src/lineage.rs` | The card (3.5), blocks and lines (3.8, points 1 to 3 and 6, 7), colours (3.6). Tests: hostile input, every choice draws, random trees. A gallery of cards and trees under `target/` |
| 1 | **B. Presets** | `src/packs.rs` | The three tables in full (3.4, 3.7), labels for persons, the words by preset. Tests of G6. A gallery of every tile |
| | *The user looks at both galleries (5.6)* | | |
| 2 | **C. Page** | `index.html`, `style.css` | The tree's forms in full, hints, Help, the preset links' look, the app bar and the forms at every width of G8, keyboard and screen reader labels |
| 2 | **D. Key, issues, large trees** (lane A's agent, continued) | `src/lineage.rs` | The key (3.12), the issues (3.13), Collapse and columns (3.8, points 4 and 5), `describe`, `seat`, `describe_chart` |
| 3 | **E. Examples and README** | `presets/`, the rows of `PRESETS` and the example tests in `src/presets.rs`, `README.md` | The example trees as 5.4 was decided, `examples_open_whole` run for trees, the README's section |
| 3 | **F. Review** | nothing: notes only | Two readers of the whole diff, one for correctness and hostile input, one for what the unit editor could have lost. One agent in real browsers: G7 and G8. One reader of every text a user reads, against rule 6.9 |

Between waves the lead merges, runs the gates, and makes any change a lane asked for in `src/main.rs` or `src/symbol.rs`. After wave 3 the lead fixes what the review found, runs every gate, and opens the pull request.

### 8.3 What each agent is given

- Its lane's row of 8.2, and the sections of this file it must read: A and D read 2, 3.2 to 3.8, 3.12, 3.13, 4.2, 6, 7. B reads 2.1, 3.4, 3.7, 4.3, 6, 7. C reads 3.1, 3.3, 3.9, 3.10, 5.1, 6, 7. E reads 3, 5.4, 6. F reads all of it.
- The path of its worktree and of its notes file.
- The commands of section 11.
- What done means for the lane: its tests, and the gates that are its to pass.
- What it must not do: edit another lane's files, run `cargo fmt`, push, stop a browser it did not start.

## 9. Running the agents

- **Two at a time, at `high` effort.** Never at the highest effort. On this account a run of 12 to 14 agents fits once in a 5-hour window, and only from the top of it. Two or three at a time has worked for a whole day.
- **Each agent keeps a notes file** and writes to it as it goes: what it did, what it found, what it left. If a run is cut off, the notes are what is left of it.
- **Each lane has a worktree made by hand**: `git worktree add .claude/worktrees/<lane> -b family-tree-<lane> <commit>`. The Agent tool's `isolation: "worktree"` starts from `main`, not from the branch being worked on. Tell the agent that its shell starts in the main checkout, so every command uses the worktree's path.
- **A lane that continues** (D after A) is sent its next brief with SendMessage, onto a new branch from the merged tip. It keeps what it has read.
- **A reviewer is given the code, not a conclusion**, a narrow brief and a time limit. Reviewers that drive browsers have taken over an hour without one.
- **A crash claim about the page is believed only after a real browser run.** A unit of a link passes through the form before it is drawn, and a test that skips that step finds crashes that cannot happen.
- **Build folders are large.** Give each worktree a `CARGO_TARGET_DIR` and delete them at the end.

## 10. Gates

| | Gate | How |
| --- | --- | --- |
| G1 | The tests pass | `cargo test`: the 56 of today and the new ones |
| G2 | The release build passes | `trunk build --release` as in 11 |
| G3 | Unit charts are unchanged | The six galleries, byte for byte against the copy of 8.1 step 1 |
| G4 | Every mode opens | In headless Chrome and Firefox: the addresses with no mode, `#mode=40k`, `#mode=opposition`, `#mode=tree`, `#mode=tree-40k`, `#mode=tree-free` reach `data-ready` with nothing in the console |
| G5 | Old links and files read the same | The 18 examples open (`examples_open_whole`). A link of each, made before the change, gives the same picture after it |
| G6 | Every preset is whole | A test: every frame and icon id of every `Pack` exists and is looked up as 3.7 says, no id twice in a list, every tie and mark id is in the tables of `lineage`, every id in `words` is in the tree's forms, every choice has its control, every choice draws |
| G7 | Layout holds | A test with random trees, partners and columns among them: no two cards overlap, no line crosses or lies on a line of another group, no line runs through a card, one box for each person, every number finite |
| G8 | The page fits | In real browsers, with touch where it applies: the app bar and the forms at 320, 360, 375, 430, 761, 768, 800, 830, 1349, 1350 and 1920 px, on every tab. Nothing is cut off or pushed out |
| G9 | Hostile input stays inert | A test as `hostile_input_stays_inert`: markup, huge numbers, `NaN`, long text and broken pictures in every field of a person and of the settings |
| G10 | A round trip loses nothing | A tree saved to a file and opened, and copied as a link and opened, is the same list |
| G11 | It can be used without a mouse | Every button, tile and target by keyboard. Each target is read out as 3.10 says |
| G12 | The wording holds | Lane F's reader finds no text against rule 6.9 |

## 11. On this machine

- Windows 11, Git Bash and PowerShell. rustc and cargo 1.94.0, Trunk 0.22.0-beta.1, Node 22.19.0, Python 3.11.4.
- Trunk needs `NO_COLOR=true` here: the machine sets `NO_COLOR=1`, which this Trunk rejects.
- Tests are five times faster with `CARGO_PROFILE_TEST_OPT_LEVEL=1`: about 9 seconds, not 45.
- `.claude/launch.json` has `trunk` and `trunk-quiet` on port 8765. Use `trunk-quiet`: it ignores `.claude`, where the worktrees are. Another session may hold the port.
- Real browsers are driven by Node scripts that start the installed Chrome and Firefox headless, each with a throwaway profile. None is in the repository: write them in the scratch folder. Stop only the browsers the script started, by process id. Never stop `chrome.exe` or `firefox.exe` by name: the user's browser is one of them.
- For widths under 512 px, emulate the device (in Chrome, `Emulation.setDeviceMetricsOverride` with touch). A headless window does not go narrower.
- The user's browser may run Dark Reader, which repaints charts. A "dark on dark" report is that extension.
- `fonts/` and `misc/` are the user's untracked files.

```powershell
$env:CARGO_PROFILE_TEST_OPT_LEVEL = '1'; cargo test
```

```powershell
$env:NO_COLOR = 'true'; trunk build --release --public-url ./
```

## 12. Measured for this spec

On 2026-12-25, at `0ddae5b`, working tree clean.

- **Tests**: 56 passed, 0 failed, 6 ignored, in 8.98 s with `CARGO_PROFILE_TEST_OPT_LEVEL=1`.
- **App bar**: a copy of the page's markup and stylesheet, without the WebAssembly, in headless Chrome at inner widths 512, 761, 768, 800, 830, 900, 1024, 1349, 1350, 1380 and 1403 px. The figures are in 5.1. Tab widths: Fantasy 69, Warhammer 40,000 138, Opposition 90, Family tree 88 px (61, 130, 82 and 80 at 830 px and under), "40K" 48, "40,000" 64.
- **Ids**: every frame and icon id in 3.7 exists. The ids in both tabs' tables were found by comparing the tables.
- **Not measured**: widths under 512 px, touch, Firefox. Nothing of section 3 has been drawn: the card's size, the marks, the levels of the lines and the twelve colours are untried until lane A's gallery.

## 13. Progress

- [x] 5.1 and 5.2 decided by the user
- [x] 5.3 to 5.7 taken as recommended
- [x] Foundation, steps 1 to 7
- [x] Wave 1: lane A, lane B
- [x] The galleries sent to the user
- [x] Wave 2: lane C, lane D
- [x] Wave 3: lane E, lane F
- [x] Review findings fixed
- [x] G1 to G12 pass
- [x] Pull request opened, left for the user to merge

## 14. What was built differently

**Text**

- Name, Title or office, Dates and Notes take 240 letters each, not 48 or 32, and are drawn on as many lines as they need. Much text is set in wider lines (`symbol::broken`). Title or office and Notes are text areas, and their line breaks are kept. The user asked for this with the build, for the labels of unit symbols too (`symbol::MAX_LABEL`).
- A tree or a chart with more text than a browser can draw has each label cut to 48 letters, and its list of issues says so.

**Drawing**

- The line to the children of a person alone starts under that person's labels, not at the foot of the frame.
- Children of the same parents who are joined in different ways share a plain solid line. Only what leads down to each child is drawn in the pattern. Rows stand further apart than on a unit chart.
- A group's colour is used once before any comes again, and is never the colour of the paper. Most themes have twelve, those that draw outlines only have eight, and those in one colour two.
- An icon on a fill too dark or too light for the ink is drawn in the colour of the paper.
- Collapse leaves every group the colour it has in the whole tree.
- Children (side by side or in a column) is read from the partner the children are listed under, then from the person, then from the tree.

**Key and issues**

- A tree that shows nothing but one kind of frame and solid lines under their usual name has no key. The custom colour of a person in no group is not in the key.
- Custom icons are last in the key, each under its Icon name (`emblemname`, text, 24), or as Custom icon if it has none. Until 2026-12-27 they were not in the key.
- Two more issues are listed: groups with the same custom colour, and in themes that draw outlines only, a custom colour too faint on the paper.

**Page and code**

- Every preset has all the ties of 3.4 and all the marks of 3.5, under names that fit it. A test holds each preset to that.
- With several partners, Move left and Move right take a partner past the one drawn next on that side, which is not the next one in the list.
- `lineage::checks` returns sentences and no person with them. New beside the functions of 4.2 are `called`, the name of a person in messages, and `sideways`, where Move left and Move right take a person.
- Captions that differ by tab are written in `index.html`: `data-t` on an element is what it says on the Family tree tab, as `data-g` is for Warhammer 40,000. `Pack::words` has those that differ by preset.
