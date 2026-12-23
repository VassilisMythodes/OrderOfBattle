# Order of Battle

A browser tool that draws order-of-battle charts and unit symbols and exports them as SVG or PNG.
It is based on the military [unit symbol generator](https://spatialillusions.com/unitgenerator/) by
Spatial Illusions, written in Rust and compiled to WebAssembly.

It has two modes. The tabs at the top of the page switch between them, and each starts a new chart.

- **Fantasy**: 26 factions (Dwarfs, Elves, Orcs, Goblins, Undead, Ogres, Lizardmen and more),
  177 unit types and 7 chart themes, from plain white to a grudge ledger on vellum, a ranger's
  pencilled map and a runestone.
- **Warhammer 40,000**: the Imperial Guard and the Space Marines, with 66 unit types and 14 chart
  themes. The seven Military themes use NATO APP-6 frames, shaped by affiliation, and include a
  field manual and a 1940s typescript. The seven Imperial themes use frames shaped by service, and
  include Munitorum parchment and a green dataslate. Unit types cover NATO icons and Imperial ones:
  Commissars, Enginseers, psykers, Ogryns, Titans, and the Space Marines' squads, Terminators,
  Dreadnoughts, Librarians, Chaplains, Apothecaries, Techmarines, vehicles and drop pods.

## Charts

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
- The page address holds the whole chart, so its link reopens the chart.
- A theme sets the background, colours, frames and connecting lines. Chart settings add a title, a
  crest, a classification marking, a motto, a border and a seal.
- Lettering: the fantasy mode uses carved capitals (Dwarven Stonecraft), and the Warhammer 40,000
  mode uses blackletter for the title, classification marking and motto and block capitals for
  unit labels. The Lettering setting changes either mode to plain military lettering, or a
  Warhammer 40,000 chart to the carved capitals.

### Command relationships and strength

- A unit's command relationship to its parent unit is organic, attached, in support or detached.
  Each is drawn with a different connecting line.
- A unit with attached subordinates is marked reinforced (+), and a unit with detached subordinates
  is marked reduced (-). Losses are shown with the status Understrength.
- Strength is drawn as a number followed by PERS, for example "531 PERS".
- A formation with a blank strength shows its total: the headquarters element (HQ personnel and HQ
  equipment) plus its organic and attached subordinate units of the same affiliation. Units in
  support, detached units and units of a different affiliation are not counted.
- Equipment entered with a quantity, such as "3 Leman Russ", is totalled the same way.

Under the chart, the page lists:

- strength and equipment figures that don't match the total of the subordinate units;
- units attached to a designation that no other unit on the chart has, or that several equally near
  units have;
- embedded individuals that have subordinates or no parent unit;
- units with the same faction, unit type and equipment but different modifiers (a unit with a custom
  icon counts as a separate unit type);
- custom colours with too little contrast against what is behind them (less than 3:1).

### Individuals

- Add individual adds a named individual to the selected unit, for example a heroic sergeant to an
  infantry platoon or a Thane to a throng. It is drawn as a small symbol next to the unit's symbol,
  with its labels beside it and no connecting line.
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
- On the deployment chart, the unit it is attached to is marked (+) and the unit it is assigned to is
  marked (-). The attached unit shows the unit it is assigned to as its higher formation, unless
  another is entered. Strength and equipment totals follow the attached units.
- On the deployment chart, dragging a unit onto another unit attaches it. Dragging it onto its parent
  unit ends the attachment.
- If two units have the same designation, the nearest one on the chart is used. Add the parent unit's
  designation to name another, such as "1st Platoon, B Company", and those of the units above it if
  needed, such as "1st Platoon, B Company, 2nd Battalion".
- Renaming or moving a unit also updates the units attached to it. If a move would leave it unclear
  which of two units with the same designation a unit is attached to, nothing is moved and a message
  explains why.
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
- Units are identical when their symbols and their displayed equipment and subordinates are the
  same. Designations, strengths, commanders and other labels can differ. If the strengths differ,
  the symbol shows the number of units and their total. Any other label is shown only if it is the
  same for all of them. A unit with an individual in it is not stacked with others.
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
- Echelon names, written as `company=Clan, regiment=Great clan`, renames echelons in the key and in
  the names of saved units. A pair that can't be read is ignored.
- Wrap long labels draws every label smaller and breaks a label that is too wide into two lines,
  which makes a wide chart narrower. A label holds up to 48 characters.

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
- The other fields are the fields of the form. Export a chart to see their names and values.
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
  An image is too large for a link. It is stored in the chart file and in the browser, and the link
  holds only a reference to it. The same link opened in another browser shows the unit type's icon
  instead, and no badge or crest.
- Honours are a row of up to ten stars, runes, skulls or notches above the echelon marks.
- Mirror the icon flips the icon, for two wings that face each other.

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
  under any unit. Save to library on the drawing pad stores a drawing or an image.
- Export library and Import library… move the saved units to another browser.
- Undo and Redo, or Ctrl+Z and Ctrl+Y outside a text field, step through the last 50 changes.

## Examples

The examples at the top of the page each replace the current chart with a finished one. The
download icon beside an example saves it as a chart file.

| Example | Mode | Theme |
| --- | --- | --- |
| The Throng of Duragrim Hold | Fantasy | Grudge ledger |
| The Horde at the Black Ford | Fantasy | Ranger's map |
| The Alliance of the West | Fantasy | Illuminated manuscript |
| The Muster of Emberdeep | Fantasy | Runestone |
| Cadian 412th Regiment | Warhammer 40,000 | Munitorum parchment |
| Siege of the Hadron Bastion | Warhammer 40,000 | Krieg trench map |
| XIV Armoured Regiment | Warhammer 40,000 | NATO, full colour |
| Task Force Sable | Warhammer 40,000 | Inquisitorial dossier |
| Cinder Wardens Chapter | Warhammer 40,000 | Ecclesiarchy missal |
| Halvardine 61st Rifles | Warhammer 40,000 | 1940s typescript |
| Relief of Corvane Hive | Warhammer 40,000 | Green dataslate |

- The Muster of Emberdeep shows the customisation options: two clans with liveries and a badge on every
  unit, a custom crest, a guild with its echelon as text in a different lettering, two mirrored
  gyrocopter flights, honours, a motto, battle honours and a custom icon.
- Cinder Wardens Chapter is a Space Marine Chapter: Chapter Command with the Librarius, Reclusiam
  and Apothecarion, the veteran, battle, reserve and scout companies, the Armoury and the fleet.
- Halvardine 61st Rifles repeats the regiment's badge on each unit and as the chart's crest, and
  distinguishes its companies by hatching.
- The Cadian, siege and armoured regiments are regimental charts: the headquarters with its staff,
  battalions under Majors, companies under Captains, platoons or tank squadrons under Lieutenants,
  and specialist companies (repair and recovery, siege engineers, the tanks' support company)
  directly under the regiment. Only a headquarters unit has the staff line, with the echelon of the
  formation it commands. Officers' tanks and Chimeras are entered in the headquarters element of
  their battalion or company, so every formation's strength adds up.
- The Cadian regiment's forward observers, snipers and recovery platoon are attached to infantry
  companies. Set View to Deployment chart to see them there.
- Relief of Corvane Hive has three top units with different commanders: an infantry battalion, a Space
  Marine strike force and an air group. Its deployment chart shows the platoons and flights that are
  attached across them.
- The Throng of Duragrim Hold, the Cadian regiment and Relief of Corvane Hive have individuals in some
  of their units.
- The Cadian and armoured regiments use the organisation chart display. The siege regiment shows
  all labels, with the location and date-time group of each unit.
- The three regimental charts have about forty units each, the Chapter about fifty, The Muster of
  Emberdeep and the Halvardine 61st Rifles about a dozen, and the others about twenty.
- The examples fill in most of the form, so their files show the names and values of nearly every
  field.

Each example is a chart file in `presets/`, listed by name in `src/presets.rs`. `cargo test` opens
every one and fails if an example has:

- a key that matches no field of the form, or an id its mode doesn't have;
- a label that is too long, or that contains a character the letterings can't draw;
- a figure that doesn't add up, units of the same type with different modifiers, or a colour with
  too little contrast;
- a chart too wide to fit a window about 1220 pixels wide without scrolling.

## Run it

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
trunk serve     # http://localhost:8080
cargo test      # checks the renderer
cargo test gallery -- --ignored   # writes target/gallery.html and target/gallery40k.html (the artwork, and a chart in every theme) and every example to target/examples/
cargo run --example outline_fonts  # outlines the fonts in fonts/ into src/typefaces.rs, after changing one
```

## Publish it

Push to `main`. The workflow in `.github/workflows/pages.yml` builds the site with Trunk and
deploys it to GitHub Pages (repository Settings, Pages, Source: GitHub Actions).

## Source files

- `src/art.rs`: the fantasy mode's artwork (frames, icons and modifiers) and the plain lettering,
  all as straight-line paths.
- `src/typefaces.rs`: the carved capitals, blackletter and block capitals, generated from the fonts
  in `fonts/` by `examples/outline_fonts.rs`.
- `src/imperial.rs`: the Warhammer 40,000 mode's frames, icons, modifiers, echelons and themes.
- `src/symbol.rs`: the fantasy mode's affiliations, echelons and themes, and the renderer, which
  draws a unit symbol or a whole chart as SVG.
- `src/own.rs`: custom drawings. It reads a drawing from its field, and converts pasted SVG path
  data or a traced image into one.
- `src/main.rs`: connects the page to the renderer.
- `src/presets.rs` and `presets/`: the example charts and the test that checks them.
- `index.html`: the page.

## Credits

Unofficial fan-made tool with original artwork. Not affiliated with or endorsed by Games Workshop.
The fantasy mode uses the font Dwarven Stonecraft by rzy/SD. The Warhammer 40,000 mode uses
Velthoven Black by Creacy Studio and Blockletter by Sharkshock, both free for personal use.
