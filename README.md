# Order of Battle

A browser tool that draws order-of-battle charts and unit symbols and exports them as SVG or PNG.
It is based on the military [unit symbol generator](https://spatialillusions.com/unitgenerator/) by
Spatial Illusions, written in Rust and compiled to WebAssembly.

It has two modes. The tabs at the top of the page switch between them, and each starts a new chart.
A third tab, Opposition, [compares two charts](#comparing-two-charts). A fourth, Family tree,
[draws trees of persons](#family-trees), such as a Dwarf clan or a Rogue Trader dynasty.

- **Fantasy**: 26 factions (Dwarfs, Elves, Orcs, Goblins, Undead, Ogres, Lizardmen and more),
  927 unit types and 7 chart themes, from plain white to a grudge ledger on vellum, a ranger's
  pencilled map and a runestone.
- **Warhammer 40,000** (the 40K tab): the forces of the Imperium, Chaos and the xenos, with 870 unit
  types and 14 chart themes. The seven Military themes include a chinagraph overlay and a 1940s typescript. They
  use NATO APP-6 frames, shaped by affiliation, except the typescript, which uses plain rectangles. The
  seven Imperial themes use frames shaped by service, and include Munitorum parchment and a green
  dataslate. Unit types include NATO icons.

Unit types are sorted into categories, such as Wood Elves or Adeptus Mechanicus. Choose a category in
the form, or enter part of a name to find a unit type in any of them.

## Charts

- Start from a template, under a new chart, fills it with blank units. Choose an echelon, such as
  Battalion, and for each level below it enter how many units there are under each unit of the level
  above. A battalion starts with three companies of three platoons each, and 0 leaves a level out. The
  new units have the faction (or service), affiliation and style of the unit that was on the chart.
- Add subordinates under any unit, or siblings beside it. Select a unit in the chart to edit it in the
  form.
- Drag a unit to move it with its subordinates. Drop it on another unit to put it under that unit, or
  on the edge of another unit to put it beside that unit. Parent unit, in the form, and the Move left
  and Move right buttons do the same without dragging.
- A chart can have several top units side by side, each with its subordinates, for formations with
  different commanders. Add sibling on a top unit adds another. Parent unit: None makes any unit a top
  unit.
- Subordinate units are drawn side by side under their parent unit. The lowest level is drawn as a
  column on a line down its left side, so a chart grows downward instead of wider. A very tall
  column is wrapped into several columns. This is the automatic layout, and it can be changed (see
  [Layout, stacks and hidden levels](#layout-stacks-and-hidden-levels)).
- The page address holds the whole chart except its [images](#images), so its link reopens the chart.
  A chart can hold 500 units.
- A theme sets the background, colours, frames and connecting lines. Chart settings add a title, a
  crest, a classification marking, a motto, a border and a seal.
- Lettering: the fantasy mode uses carved capitals (Dwarven Stonecraft), and the Warhammer 40,000
  mode uses blackletter for the title, classification marking and motto and block capitals for
  unit labels. The Lettering setting changes either mode to plain military lettering, a
  Warhammer 40,000 chart to the carved capitals, or a fantasy chart to blackletter (Grenze Gotisch)
  or rune-style capitals (Norse).

### Command relationships and strength

- A unit's command relationship to its parent unit is organic, attached, in support or detached.
  Each is drawn with a different connecting line.
- A unit with attached subordinates is marked reinforced (+), and a unit with detached subordinates
  is marked reduced (-). Losses are shown with the status Understrength.
- Strength is drawn as a number followed by PERS, for example "531 PERS".
- A formation with a blank strength shows the calculated total: the headquarters element (HQ
  personnel and HQ equipment) plus the organic and attached subordinate units of the same
  affiliation. Units in support, detached units and units of a different affiliation are not counted.
  The form shows the total on the administrative chart under the Strength field.
- Equipment entered with a quantity, such as "3 Leman Russ", is totalled the same way.
- A unit with no subordinates to count adds its strength and equipment to the totals above it. Its HQ
  personnel count only if its strength is blank, and its HQ equipment only if its equipment is blank.
- Identical units, in the form, draws one symbol with 2 to 4 stacked frames. Strength, equipment and
  the headquarters element are entered for one unit, and the chart multiplies them. A unit with a
  strength of 100 and 3 identical units is drawn with 300 PERS and counts as 300 in every total above
  it. The subordinates of a stacked unit are entered and drawn for one of the identical units.
- A strength or a quantity of equipment that doesn't match the calculated total is allowed. The
  symbol is marked "Check total" on the page, but not in exports, and the figure is listed under the
  chart. Correct the figure, clear it, or tick Override to keep all the figures entered for that unit.
- Overridden figures count in the totals of the formations above the unit. Until then, those totals
  use the calculated ones.

Under the chart, the page lists:

- units whose strength or equipment doesn't match the calculated total, each with an Override button;
- units attached to a designation that no other unit on the chart has, or that several equally near
  units have;
- embedded individuals that have subordinates or no parent unit;
- units with the same faction, unit type and equipment but different modifiers (a unit with a custom
  icon counts as a separate unit type);
- custom colours with too little contrast against what is behind them (less than 3:1).

### Individuals

- Add individual adds a named individual to the selected unit, for example a heroic sergeant to an
  infantry platoon or a Thane to a throng. It is drawn as a small symbol next to the unit's symbol,
  with its labels beside it. A dashed line connects it to the unit, and follows it to another unit
  when it is moved or attached there.
- An individual has the same fields as a unit. Its strength and equipment are not added to the unit's
  totals.
- To move an individual, drag it onto another unit or change its parent unit.
- Command relationship: Embedded individual turns a unit into an individual. The unit needs a parent
  unit and can't have subordinates. Otherwise it is drawn as a unit.

### Assigned and attached units

- A unit is assigned to its parent unit. Attached to names another unit on the chart that it is
  attached to, for example a mortar platoon attached to an infantry company.
- View switches between two charts of the same units. The administrative chart draws every unit under
  the unit it is assigned to. The deployment chart draws each attached unit, with its subordinates,
  under the unit it is attached to.
- View can also show both charts side by side, to compare and edit them. A unit selected on one chart
  is highlighted on the other. A unit can be dragged from one chart to the other: dropped on the
  administrative chart it gets a new parent unit, and dropped on the deployment chart it is attached.
  While both are shown, an export contains both charts in one image.
- On the deployment chart, the unit it is attached to is marked (+) and the unit it is assigned to is
  marked (-). The attached unit shows the unit it is assigned to as its higher formation, unless
  another is entered. Strength and equipment totals follow the attached units.
- On the deployment chart, dragging a unit onto another unit attaches it. Dragging it onto its parent
  unit ends the attachment.
- If two units have the same designation, the nearest one on the chart is used. Add the parent unit's
  designation to name another, such as "1st Platoon, B Company", and those of the units above it if
  needed, such as "1st Platoon, B Company, 2nd Battalion".
- A unit stays attached to the same unit when units are renamed, moved, added or deleted. If the unit
  it is attached to is deleted, the attachment ends and a message says so. If two units have the same
  designation, give the units above them different designations. Otherwise, an attachment to one of
  them can move to the other.
- Nothing is moved, and a message explains why, if the move would attach a unit to a different unit
  with the same designation, or would make an individual of a unit that has units attached to it.
- If a unit's assigned formation isn't on the chart, set the command relationship to Attached and
  enter that formation as the higher formation. If the unit it is attached to isn't on the chart, set
  the command relationship to Detached.

### Layout, stacks and hidden levels

- Layout, in the chart settings, draws the units under each unit side by side (horizontal) or in one
  column (vertical). Subordinate layout, in the form, sets this for the units directly under the
  selected unit. A single subordinate unit is always drawn straight below its parent unit.
- Stack identical subordinates draws identical units that are next to each other as one symbol with
  stacked frames, for example "1st–5th Company" with a strength of "5 × 120 PERS". It applies to
  every level below the unit, so on each top unit it stacks the whole chart. A regiment of three
  battalions, 199 units down to its squads, is drawn as five symbols.
- Units are identical when their symbols, images and displayed equipment and subordinates are the
  same. Designations, strengths, commanders and other labels can differ. If the strengths differ,
  the symbol shows the number of units and their total. Any other label is shown only if it is the
  same for all of them. A unit with an individual in it is not stacked with others, and a collapsed
  formation is not stacked with a unit that has no subordinates.
- Move left and Move right move a stack as one, except while only the deployment chart is shown. Parent
  unit moves only the first unit of a stack.
- Collapse hides the subordinates of the selected unit. Levels shown, in the chart settings, sets how
  many levels of the whole chart are drawn. Individuals stay visible with their unit.
- Stacked and hidden units stay in the chart's link and file, and count towards every total. A
  collapsed formation stays in the key's strength table.
- The page shows the number of units under each such symbol. Exports leave it out.

### Display and key

- Display shows all labels, or an organisation chart, which hides each unit's direction of movement,
  location and date-time group. It can also show the designation and strength only, or all labels
  except notes.
- The key is on by default. It shows every symbol the chart uses, in a grid read down each column
  with the largest echelon first, and the strength of every formation. It is placed in free space
  at the bottom of the chart, where it adds the least height.
- The key lists up to 40 kinds of equipment for each formation, and fewer on a chart with more than 50
  formations. A list that is cut short ends in "and more".
- Echelon names, written as `company=Clan, regiment=Great clan`, renames echelons in the key and in
  the names of saved units. A pair that can't be read is ignored.
- Wrap long labels draws every label smaller and breaks a label that is too wide into two lines,
  which makes a wide chart narrower. A label holds up to 240 characters. One of
  more than 48 is broken onto as many lines as it needs, and the labels under it move down. A line
  break in Equipment, Notes or Battle honours is kept.

### Size on the page

The chart uses the full width of the window and is drawn at half size where there is room. Max
width and Max height, in pixels, limit it further: the chart is scaled down to fit, to no less than
a quarter size, and beyond that it scrolls. The two limits are saved in the browser. They are not
part of the chart, so links and chart files don't include them.

## Chart files

Save chart downloads the chart as a JSON file to edit by hand or share. Open… opens one, in the mode
the file names.

- `unit` is the top unit, or a list of units if the chart has several top units.
- Each unit lists its subordinate units under `subordinates`. An individual is a subordinate with
  `"relation": "embedded"`.
- The other fields are the fields of the form. Use Save chart and open the file to see their names
  and values.
- A missing field takes the form's default value. `true` and `false` tick and clear a checkbox, and
  numbers can be written without quotes.
- A key that matches no field of the form is ignored.
- An older file that uses `"attached": true` opens with that unit attached.

```json
{
  "mode": "40k",
  "look": { "style": "munitorum", "title": "Taros Campaign" },
  "unit": {
    "folk": "guard", "icon": "aquila", "size": "army", "labels": true, "name": "4621st Army",
    "subordinates": [
      { "folk": "guard", "icon": "infantry", "size": "regiment", "labels": true, "name": "Tallarn 22nd" },
      { "folk": "mechanicus", "icon": "enginseer", "size": "squad", "relation": "support" }
    ]
  }
}
```

## Comparing two charts

The Opposition tab compares two chart files, such as the two forces before a battle.

- Save each chart with Save chart. On the Opposition tab, open one with Open first chart… and the other
  with Open second chart…. One can be a fantasy chart and the other a Warhammer 40,000 chart.
- A table compares the commanders, the strength, the number of units, the units of each echelon, the
  embedded individuals, the units that are planned, understrength, destroyed or dummies, the types of
  the units without subordinates, and the equipment. A row that would be empty for both forces is left
  out.
- Headquarters units are counted in one row, not with the units of their echelon.
- The force ratio compares strength only, to one decimal place.
- Only units that count in the [calculated total](#command-relationships-and-strength) of the chart are
  compared, so units in support, detached units and units of a different affiliation are left out.
- Echelons have their standard names, not those of a chart's Echelon names setting.
- Under the table, both charts are drawn as they were saved. A chart with both views is drawn as an
  administrative chart. Charts can't be edited on this tab.
- The page address holds both charts except their images, so its link reopens the comparison.
- Export SVG and Export PNG export the table and both charts in one picture.

## Family trees

The Family tree tab draws a tree of persons: a family, a noble house, a dynasty, or any other group in
which each person stands under another. Each person has a frame, an icon, a name, a title or office,
dates and notes, and can have an image. A tree can hold 500 persons, and can have several top persons.

- Add child adds a person under the selected person. If that person has partners, the new person is a
  child of that person and the last partner. Add sibling adds a person under the same person or couple,
  and Add partner adds a spouse. A new person is blank, but has the frame of the selected person. A new
  child or sibling also has the same group.
- Drag a person to move them together with their partners and everyone below them, or change Placed
  under in the form. Delete removes the same persons. On a partner, both include the children of that
  couple.
- Name, Title or office, Dates and Notes take up to 240 characters each. Long text is drawn on several
  lines.
- Status marks a person as deceased, disowned or uncertain. Mark above the frame marks the head of a
  house, the heir or the regent.
- An image, such as a portrait, can be drawn above a person's symbol or in its place, as on
  [a unit](#images).
- A custom icon, a drawing or an image can replace a person's icon, as on
  [a unit](#icon-badge-and-crest).
- The page address holds the whole tree except its images. Undo, the themes, the letterings and the
  export as SVG or PNG work as they do for a chart.

### Presets

The presets above the tree have different frames, icons and terms. Choosing another preset starts
a new tree.

- **Warhammer Fantasy**: 12 frames for the peoples of the Old World and beyond, and 33 icons such as
  Thane, Bretonnian Duke or Vampire Lord. It has the themes of the Fantasy tab.
- **Warhammer 40,000**: 11 frames for the services of the Imperium, Chaos and the xenos, and 32 icons
  such as Rogue Trader, Navigator or Inquisitor. It has the themes of the 40K tab.
- **Free-form**: 12 plain shapes and 31 icons named by what they show, for a tree of any kind. It has
  the themes of the Fantasy tab. Lines are named by how they look and marks are numbered (`head`, `heir`
  and `regent`, in that order). Names in the key gives them other names. A chain of command can be drawn
  this way.

### Partners and children

- A person's partners are drawn beside them, joined by a double line (spouse) or a dashed line
  (consort). If there are several partners, the lines are numbered.
- A person placed under a partner is a child of that couple. The line to the child starts between the
  two. A person placed directly under another is a child of that person alone.
- Everyone else is drawn below the person above them. The line shows how they are joined: solid for a
  child, dashed for an adopted child, dotted for an illegitimate child, dash-dot for a retainer, and
  with crosses for a successor who is not a relative.
- Partners can't have further partners, and their parents can't be shown. A person can be on the tree
  only once.
- Children are drawn side by side or in a column. Layout, in the tree settings, sets this for the whole
  tree, and Children, in the form, for one person. A column is used only if all the children have the
  same parents.
- Collapse hides everyone below a person, but not the person's partners. On a partner, it hides the
  children of that couple. Hidden persons stay in the tree's link and file.

### Groups and colours

- A group is a house, a clan, a dynasty or any other name. All persons of a group have the same colour.
  The theme gives each group a different one, and starts again after the last: after 12 groups in most
  themes, 8 in themes that draw outlines only, and 2 in black and white and other themes of one colour.
- A custom colour set for one person of a group applies to the whole group. If several persons of the
  group have one, the first on the tree is used.
- A person without a group has no fill, or a custom colour that applies to that person alone.

### Key

- The key under the tree shows the groups with their colours, and the lines, marks, statuses, frames and
  icons that the tree shows. A tree that shows nothing but one kind of frame and solid
  lines has no key.
- A custom icon is shown in the key under its Icon name, or as Custom icon if it has none.
- Names in the key, written as `child=Reports to, head=Director`, renames lines and marks in the key.
  The names that can be changed are `child`, `adopted`, `natural`, `sworn`, `successor`, `spouse`,
  `consort`, `head`, `heir` and `regent`.

### Tree files

Save tree downloads the tree in the format of a [chart file](#chart-files), and Open… opens it. A tree
file opens only on the Family tree tab, and a chart file only on the other tabs.

- `mode` is the preset: `tree` (Warhammer Fantasy), `tree-40k` or `tree-free`.
- `unit` is the top person, or a list of the top persons. Each person lists the persons under them as
  `subordinates`: partners, retainers and the children of that person alone. The children of a couple
  are listed under the partner.
- `name`, `notes`, `folk` (the frame), `icon`, `emblem`, `emblemname`, `image`, `imageonly`, `fill`,
  `colour`, `layout` and `collapsed` are written as for a unit. `fill` is `custom` or left out. The
  fields below are only in tree files, or have other values there.

| Field | Holds |
| --- | --- |
| `role` | Title or office. `\n` starts a new line. |
| `dates` | Dates, as text |
| `group` | House, clan, dynasty or other group |
| `status` | `deceased`, `exiled` or `uncertain`. Left out for a living person. |
| `tie` | How the person is joined to the person above: `adopted`, `natural` (illegitimate child), `sworn` (retainer), `successor`, `spouse` or `consort`. Left out for a child. |
| `rank` | The mark above the frame: `head`, `heir` or `regent` |
| `flow`, under `look` | `vertical` draws children in a column. Left out, they are drawn side by side. |
| `keynames`, under `look` | Names in the key |

```json
{
  "mode": "tree",
  "look": { "style": "ledger", "title": "House Aldo" },
  "unit": {
    "name": "Aldo", "group": "House Aldo", "folk": "manling", "icon": "lord", "rank": "head",
    "subordinates": [
      { "name": "Berta", "tie": "spouse", "folk": "manling",
        "subordinates": [
          { "name": "Cuno", "group": "House Aldo", "folk": "manling", "rank": "heir" }
        ] },
      { "name": "Falk", "role": "Steward", "tie": "sworn", "folk": "manling" }
    ]
  }
}
```

### Add a preset

A preset is one `Pack` in the list `PACKS` in `src/packs.rs`: a mode, a label, the tab whose themes it
uses, and lists of frames, icons, lines, marks and captions with their labels. Frames and icons are
named by their ids in `src/art.rs` and `src/imperial.rs`. The list of lines and the list of marks name
every one that `src/lineage.rs` draws. The page builds the preset's link, lists and tiles from the
`Pack`, and `cargo test` checks that every id exists. Without an example tree in `src/presets.rs`, the
Examples menu of the preset is empty.

## Customising a unit

The Customise section of the form changes the selected unit only.

### Colours

- A second colour splits the fill according to the livery: vertical or horizontal halves, quarters,
  a diagonal band in either direction, a vertical band, a horizontal band or the top third.
- The icon colour applies to the icon, the modifiers inside the frame, the icon text and the text
  above and below the icon. Everything outside the frame (labels, echelon marks, staff line and
  arrow) keeps the theme's colour, so it stays readable on the background.
- The outline can be heavy or double. Hatching (diagonal, crossed or vertical) distinguishes units in
  black-and-white themes.
- A colour name, such as "Clan Ironhand" or "2nd Company", is shown in the key.
- In the themes drawn in outline (the ranger's map and the chinagraph overlay), a custom colour is
  the colour the symbol is drawn in.

### Text

- Text above or below the icon: up to four characters, shown when no modifier is set there.
- Echelon as text, such as "CLAN" or "COY", replaces the echelon marks. The task force bracket, the
  feint or dummy chevron and the strength are drawn above it as usual.
- A motto and battle honours are drawn on two more rows under the labels on the right.
- A unit can use a different lettering from the rest of the chart.
- When a unit uses any of these, the key adds Label positions: a sample symbol with the name of each
  field written where that field is drawn.

### Icon, badge and crest

- A custom icon replaces the unit type's icon and is drawn in the icon colour.
- A badge is drawn beside the frame, under the labels on the right, the way a regiment's badge is
  repeated on each of its units.
- Crest: Custom in Chart settings gives the chart a custom crest.
- Draw any of the three on the drawing pad, a grid the size of the icon's box. A click adds a point,
  a click on the first point closes and fills the shape, and Enter ends a line.
- Or paste SVG path data, whose curves are converted to straight segments, or trace the dark shapes
  of an image on a light background.
- A drawing is stored in its field as a path of straight lines, such as `M10,90 L50,10 L90,90 Z`.
  Closed shapes are filled and open ones are drawn as lines. It can be edited by hand in a chart
  file, and links and files include it like any other field.
- An image (PNG, JPEG or WebP) can be used as it is, scaled down to 160 pixels on its longest side.
- Honours are a row of up to ten stars, runes, skulls or notches above the echelon marks.
- Mirror the icon flips the icon, for two wings that face each other.

### Images

- Choose image… in the Image section adds an image to the selected unit, for example a portrait or a
  photo of a miniature. It is drawn above the symbol with its shape kept, on the chart and in exports.
  Remove image removes it.
- Replace the symbol and labels with the image draws only the image, without the frame, the icon, the
  marks and the labels. The option appears once there is an image. The form keeps the details. A unit's
  figures still count towards the totals and the key's strength table, but its symbol is left out of the
  key. Identical units are drawn as sheets behind the image.
- Each unit, individual or person can have one image. Duplicate copies it. Added units and persons
  start without one, and Copy style leaves it out.
- An image (PNG, JPEG or WebP) is scaled down to 400 pixels on its longest side, or less if it has a lot
  of detail.
- An image, here or as an icon, badge or crest, is too large for a link. It is stored in the chart file
  and in the browser, and the link holds only a reference to it. The same link opened in another browser
  shows no images. It draws the symbol and labels that an image replaced, and the unit type's icon in
  place of an image used as the icon.
- If the browser can't store an image, for example because its storage is full, the link holds the
  image itself. A chart with images on many units can then be too large for a link, and a message says
  so. Save chart keeps the chart in a file, which opens in a browser that has room for the images.

### Reusing styles and units

- Copy style and Paste style copy a unit's colours, outline, hatching, lettering and badge to
  another unit.
- Apply to subordinates copies the selected unit's style to all its subordinates once. Later changes
  are not passed on.
- Reset style restores the default style.
- Duplicate copies the selected unit and its subordinates, for example to build three identical
  companies.
- Save unit as file downloads the selected unit and its subordinates in the chart file format.
  Insert unit file… adds a file's unit under the selected unit, if it is from the same mode.
- Save to library stores a unit and its subordinates in the browser, as a tile that can be added
  under any unit. Save to library on the drawing pad stores a drawing or an image. The library holds
  100 units, or fewer if they have images, Fantasy and Warhammer 40,000 together.
- Export library and Import library… move the saved units to another browser. Saved drawings, 40 at
  most, aren't included.
- Undo and Redo, or Ctrl+Z and Ctrl+Y outside a text field, step through the last 50 changes.

## Examples

The examples at the top of the page each replace the current chart with a finished one. The
download icon beside an example saves it as a chart file. Each mode has a small, a medium and a
large chart. The larger the chart, the more labels and notes its units have. Each mode also has six
more charts under the heading Other. The Family tree tab has six trees: four small ones, a medium one
and a large one.

| Example | Mode | Size | Theme |
| --- | --- | --- | --- |
| 3rd Middenland Halberdiers | Fantasy | Small | Plain |
| Karaz-a-Karak and Karak Kadrin | Fantasy | Medium | Grudge ledger |
| Grand Alliance | Fantasy | Large | Illuminated manuscript |
| Dwarf Band of Misfits | Fantasy, Other | Small | Runestone |
| Empire Veteran Mercenaries | Fantasy, Other | Medium | Ranger's map |
| Ogre Host of Four Tribes | Fantasy, Other | Large | Forge |
| Norscan Raiding Fleet | Fantasy, Other | Small | Runestone, Norse lettering |
| Vampire Counts Household | Fantasy, Other | Medium | Grudge ledger, blackletter |
| Skaven Warlord Clan | Fantasy, Other | Medium | Forge |
| Ultramarines 1st Demi-Company | Warhammer 40,000 | Small | Ecclesiarchy missal |
| Cadian 731st Infantry Regiment | Warhammer 40,000 | Medium | Munitorum parchment |
| Army Group Meridian | Warhammer 40,000 | Large | NATO, full colour |
| Assassinorum Execution Force | Warhammer 40,000, Other | Small | Officio Prefectus |
| Inquisitorial Kill Team | Warhammer 40,000, Other | Medium | Inquisitorial dossier |
| Custodes Detachment | Warhammer 40,000, Other | Small | Mechanicus noosphere |
| Death Guard Vectorium | Warhammer 40,000, Other | Small | Krieg trench map |
| Rogue Trader Expedition | Warhammer 40,000, Other | Medium | Green dataslate |
| Hostile Ork Waaagh! | Warhammer 40,000, Other | Medium | Chinagraph overlay |
| Dwarf Clan Copperlamp | Family tree, Warhammer Fantasy | Small | Runestone |
| Dwarf Clan Quernstone | Family tree, Warhammer Fantasy | Small | Grudge ledger |
| Noble House of Tessenau | Family tree, Warhammer Fantasy | Large | Illuminated manuscript, blackletter |
| Rogue Trader Dynasty | Family tree, Warhammer 40,000 | Small | Mechanicus noosphere |
| Imperial Guard Command | Family tree, Warhammer 40,000 | Medium | Munitorum parchment |
| Harbour Rescue Service | Family tree, Free-form | Small | Plain |

- The small charts have six or seven symbols, and the five under Other 15 to 23. Each unit shows its
  designation and strength, with its commander or a named individual.
- The medium charts have about 25 symbols, and the six under Other 27 to 37. Most units also show
  their equipment, and some have notes.
- The large charts have 55 and 62 symbols. Each unit also shows its location, date-time group and
  notes. The three armies of the Grand Alliance and the three regiments of the Army Group have a
  motto, a battle honour and a badge. The Ogre host, under Other, has 48 symbols and the labels of a
  medium chart.
- In the charts under Other, most units have one or two named individuals attached, such as a
  Vindicare Assassin, a Hospitaller, a Giant Slayer or an unlicensed wizard.
- The Hostile Ork Waaagh! is an enemy order of battle, as the intelligence section of an Imperial
  Guard regiment keeps it. Its units are hostile, two are unidentified and one is neutral. Strengths
  are estimates such as 200? and 800+. Two units are understrength, one is destroyed, one is
  anticipated and one is a dummy position. Many have a grid reference, a date-time group or a
  direction of movement.
- The Rogue Trader Expedition has the frames of eight services in one chart, with a Kroot kindred
  attached to the household troops.
- The Death Guard Vectorium has squads of seven and a strength of 343, which is seven times seven
  times seven.
- The Skaven Warlord Clan has contingents hired from the four Great Clans. Each clan has one colour.
- The Vampire Counts Household uses the blackletter lettering and the Norscan Raiding Fleet the
  rune-style capitals. In the Norscan fleet the crews are drawn under their longships, one ship is
  destroyed and one crew has battle honours.
- The chart of Karaz-a-Karak and Karak Kadrin has two commands: the throng of Karaz-a-Karak under High
  King Thorgrim, and the throng of Karak Kadrin under King Ungrim. Each hold has one colour.
- In the Grand Alliance the Empire's units have the colours of their provinces or cities, and the
  Dwarfs those of their holds. Most of the Empire veterans have the colours of the province or city
  they once served.
- Army Group Meridian also has two commands. Ground Command, under a general, has an infantry and an
  armoured regiment. Air Command, under an Imperial Navy admiral, has an air wing and an attached drop
  troop regiment. Each regiment has one colour.
- The Inquisitorial Kill Team has two commands: the storm troopers and retinue of an Inquisitor of
  the Ordo Hereticus, and a Mission of the Order of the Bloody Rose under a Canoness.
- The Ogre host has two commands of two tribes each, one under a Tyrant and one under a Slaughtermaster.
  Each tribe has one colour.
- The four charts with two commands, the Grand Alliance, and the Norscan, Vampire Counts, Skaven,
  Death Guard and Rogue Trader charts have units attached to other formations. Set View to Deployment
  chart to see them there. In the four with two commands, some of these units serve under the other
  commander.
- The Cadian regiment has a headquarters with its staff, battalions under Majors, companies under
  Captains, and a repair company directly under the regiment. Only the headquarters unit has the staff
  line, with the echelon of the formation it commands.
- The small family trees have 8 to 12 persons, the medium one 24 and the large one 45. All of the
  persons, clans, houses and regiments in them are invented.
- Clan Copperlamp is the simplest: three generations and two marriages, with a name, an office and dates
  for each person and no notes.
- Clan Quernstone has members of four clans, each in one of the theme's colours, with an adopted child,
  a Slayer, and a Runesmith who took over the forge of the clan's Runelord.
- In the Rogue Trader dynasty, the first holder of the warrant has children by a spouse and by a
  consort. The present holder is lost in the warp, so a brother is regent for the heir. The house has a
  custom colour and a crest.
- Imperial Guard Command is the chain of command of a Vostroyan regiment, from the General above it down
  to the Lieutenants. Custom icons show the rank of each officer. Two posts are held by acting
  commanders, and lines to a successor show who replaced a dead officer. Names in the key names the other
  lines Under command, Attached and In support.
- The Noble House of Tessenau has six generations and ten families, each in one colour. Its second baron
  had two wives and a mistress. The younger line disputes the title, and the notes say on what ground.
- The Harbour Rescue Service is a civilian chain of command. Names in the key names its lines Reports to,
  Seconded to and Advises.
- Between them the examples use most of the form's fields, so their files show the names and values
  of those fields.

Each example is a chart or tree file in `presets/`, listed by name in `src/presets.rs`. `cargo test`
opens every one and fails if an example has:

- a key that matches no field of the form, or an id its mode doesn't have;
- a label that is too long, or that contains a character the letterings can't draw;
- a custom icon without an Icon name for the key;
- a figure that doesn't add up, units of the same type and equipment with different modifiers, or a
  colour with too little contrast;
- a chart too wide to fit a window about 1220 pixels wide without scrolling.

It also fails if the trees together leave out a line, a mark or a status.

## Run it

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
trunk serve     # http://localhost:8080
cargo test      # checks the renderer
cargo test gallery -- --ignored   # writes target/gallery.html and target/gallery40k.html (the artwork, and a chart in every theme), every example to target/examples/, target/tree-gallery.html and target/tree-tiles.html (the Family tree tab), and target/own-*.html (customised units and their key)
cargo run --example outline_fonts  # outlines the fonts in fonts/ into src/typefaces.rs, after changing one
```

## Publish it

Push to `main`. The workflow in `.github/workflows/pages.yml` builds the site with Trunk and
deploys it to GitHub Pages (repository Settings, Pages, Source: GitHub Actions).

The workflow installs fixed versions of Trunk and wasm-bindgen and checks each download against a
SHA-256 checksum. If `Cargo.lock` moves to another version of wasm-bindgen, change its version and
checksum in the workflow too. Until then the build stops.

## Source files

- `src/art.rs`: the fantasy mode's artwork (frames, icons and modifiers) and the plain lettering,
  all as straight-line paths, and the categories of the unit types.
- `src/typefaces.rs`: the carved capitals, blackletter, block capitals and rune-style capitals,
  generated from the fonts in `fonts/` by `examples/outline_fonts.rs`. The font files are not in the
  repository. To run it, put them in `fonts/` under the paths listed in `FACES` in that file.
- `src/imperial.rs`: the Warhammer 40,000 mode's frames, icons, categories, modifiers, echelons and
  themes.
- `src/symbol.rs`: the fantasy mode's affiliations, echelons and themes, and the renderer, which
  draws a unit symbol or a whole chart as SVG.
- `src/own.rs`: custom drawings. It reads a drawing from its field, and converts pasted SVG path
  data or a traced image into one.
- `src/lineage.rs`: the renderer of the Family tree tab, and the issues it lists.
- `src/packs.rs`: the presets of the Family tree tab.
- `src/main.rs`: connects the page to the renderers.
- `src/presets.rs` and `presets/`: the example charts and trees, and the tests that check them.
- `unit-icons/`: the 54 icons that were added to the library of 1,500 for the forces in
  `imperial-forces-categories.md`, as SVG files. The same artwork is in `src/imperial.rs`.
- `index.html`, `style.css` and `icons.svg`: the page, its styles and the icons of its buttons.

## Credits

Unofficial fan-made tool with original artwork. Not affiliated with or endorsed by Games Workshop.
The fantasy mode uses the fonts Dwarven Stonecraft by rzy/SD, Grenze Gotisch by Omnibus-Type and
Norse by Joël Carrouché. Grenze Gotisch is used under the SIL Open Font License, and the outlines of
its letters in `src/typefaces.rs` stay under that licence (`OFL-GrenzeGotisch.txt`). Norse is free
for personal and commercial use. The Warhammer 40,000 mode uses Velthoven Black by Creacy Studio and
Blockletter by Sharkshock, both free for personal use.
