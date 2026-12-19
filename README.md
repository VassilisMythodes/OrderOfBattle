# Order of Battle

Unit marks cut the Dwarf way. A browser tool that draws order-of-battle symbols for Dwarfs,
Manlings, Elves, Orcs, Goblins and twenty more folk, from Skaven and the Undead to Ogres and
Lizardmen, with some 180 unit types, and saves them as SVG or PNG, in seven looks for the whole chart,
from plain white and a grudge ledger on yellowed vellum to a ranger's pencilled map and pale runes cut
in slate. It is modelled on the military
[unit symbol generator](https://spatialillusions.com/unitgenerator/) by Spatial Illusions, written
in Rust and compiled to WebAssembly.

A second mode, Warhammer 40,000, draws the order of battle of an Imperial Guard army: NATO APP-6
style frames and unit icons alongside Imperial ones (Commissars, Enginseers, psykers, Ogryns, Titans
and more) and the Space Marines' own (battleline, close support and fire support squads, veterans,
Terminators, Dreadnoughts, Librarians, Chaplains, Apothecaries, Techmarines and their vehicles),
frames by service for the Imperial looks, and fourteen looks of its own, from a NATO
field manual and a 1940s typescript to Munitorum parchment and a green-phosphor dataslate. In either
mode a look can carry a title, a crest, a marking, a motto, a border and a wax seal. The fantasy mode letters every
label and title in roughly carved Dwarf capitals, and the figures and marks the carving lacks with
the pen's, drawn with a broad nib. The Imperial Guard sets a chart's title,
marking and motto in blackletter, as they are written, and the labels of its units in block capitals.
The Lettering choice gives a chart in either mode the even pen of a staff chart instead, and an
Imperial Guard chart the carved capitals. The tabs at the top switch modes, each to a fresh chart.

Marks can be hung under one another to build an order-of-battle chart: add subordinates under any
unit, or siblings beside any unit but the top one, pick a unit in the chart to edit it in the same
form, and save the whole chart as SVG or PNG. Units stand side by side under the unit above them.
The lowest level is the exception, as on a staff chart: when none of the units under a unit, other
than the top one, has units of its own, they stand in a column hung from a line down its left, so a
chart grows downward instead of wider.
The address bar holds the whole chart, so its link reopens it.

Each unit stands to the unit above it as one of its own (organic), attached to it (from elsewhere,
under its command), in support of it (under its own command) or detached from it (its own, serving
elsewhere), each with a line of its own. Units attached to a unit mark it reinforced (+), units
detached from it reduced (-); losses are a status of their own, understrength. A strength is drawn
with what it counts, "531 PERS" or "1,250 STRONG", and a formation whose strength is left blank shows
it added up: what its own command holds, in two fields of its own, and all that the units under its
command hold, its own and attached ones of its standing. Equipment written with numbers, "3 Leman
Russ", adds up the same way. Under the chart the page lists every given figure that does not add up,
units alike in folk, type and wargear that wear different marks in their frames (a unit wearing a
device of its own is a type of its own), and a colour picked for a unit that stands too close to
what lies under it to be read, under about 3 to 1 in contrast.

The Display choice shows a chart as a situation, as it has always been drawn, or as an
organisational chart, an order of battle as it is printed, without each unit's direction of
movement, location and time. A key, on by default, shows every symbol the chart uses, in a grid
read down each column with the echelons largest first, and the strength of every formation; it
stands in the clear ground at the chart's foot where it leaves the chart least tall. A stack of units that hangs far below the rest of the chart is wrapped into more
columns.

On the page the chart has the whole width of the window, and is drawn at half size where there is
room. Max width and Max height, in pixels, hold it to less: the chart is drawn smaller to fit, down
to a quarter size, and past that its sheet scrolls. The browser keeps those two limits for the next
visit; they are no part of a chart, so no link or saved file carries them.

Save chart JSON writes the chart as a file to edit by hand and share, and Open chart JSON opens one,
in the mode the file names. Each unit lists the units under it as its `subordinates`. Its other
fields are the form's own: export a chart to see their names and values. A field left out takes the
form's default, `true` and `false` tick and clear a box, numbers may be written bare, and a key the
form has no field for is ignored. A file from before relations, with `"attached": true`, opens with
that unit attached.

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

## Each unit its own

Under Make it your own, a unit takes colours of its own. A second colour divides its field: halved
either way, quartered, a bend either way, a stripe down the middle, a bar across or the top third,
the livery of a Dwarf clan or a Space Marine Chapter. The icon, the marks inside the frame, an
inscription and any text in a slot take a colour of their own, the charge, while all that stands on
the paper, labels, size marks, staff and arrow, keeps the mark's ink, so that a light charge on a
dark field does not vanish from white paper. The rim may be heavy or double, and hatching, diagonal,
crossed or upright, tells units apart where a look prints in black and white. A name for what the
colours stand for, "Clan Ironhand" or "2nd Company", is for the key. In the looks drawn in outlines,
the ranger's map and the map overlay, a custom colour is the colour the mark is drawn in.

It takes words of its own: up to four letters in the slot above or below the icon where no mark is
picked, a clan's rune or a company's number; its echelon written out, "CLAN" or "COY", in place of
its marks, with the bracket, chevron and strength stacked on it as on them; a motto and its deeds,
or battle honours, on two more rows under the labels on the right; and a lettering of its own,
apart from the chart's. The look's Names of the sizes of unit, written `company=Clan, regiment=Great
clan`, calls each echelon as the chart's own setting calls it, in the key and in the name a saved
mark is given; a pair it cannot read is passed over. Long labels on two lines draws every label of
the chart smaller and breaks one wider than its room in two, which makes a wide chart narrower, and
Display can leave out all but names and strengths, or only the notes. A label takes 48 letters.
When any unit of a chart uses one of these rows, its key adds Reading a mark: a mark with the name
of each field written where that field stands.

It takes heraldry of its own: a device worn as its icon, in place of the unit type and in the charge
colour, or as a badge beside the frame, under the labels on the right, as a regiment's badge is worn
by each of its units; and Your own under Crest gives the chart a crest of its own. A device is cut on
the drawing pad, a grid as large as the icon's box: a click adds a point, a click on the first point
closes the shape, which fills it, and Enter ends a line. Or it is pasted as the `d` of an SVG path as
other programs write it, its curves cut into straight runs, or traced from the dark shapes of a
picture on a light ground. Whichever way it comes, it is written into its field as a path of
straight lines, `M10,90 L50,10 L90,90 Z`, a closed shape filled and an open one drawn as a line, to
edit by hand in a JSON file, and the link and the files carry it as they carry any field. A picture
can also be worn as it is, a PNG, JPEG or WebP shrunk to 160 pixels on its longest side. That one is
too large for a link: it lives in the chart's JSON file and in this browser, and the link holds only
a reference to it, so the same link opened in another browser shows the unit type's icon where the
picture was, and no badge or crest. Honours are a row of up to ten stars, runes, skulls or notches
over the size marks, and a tick turns the icon to face the other way, for two wings that face one
another.

And all of it can be used again. Copy look and Paste look carry a unit's colours, rim, hatching,
lettering and badge to another unit; Dress all under it alike gives its look to every unit under it,
once, so that a later change reaches none of them; Clear look puts it back as the form starts. Add
twin adds a copy of the picked unit and all under it beside it, for building three companies alike.
Save unit JSON saves the picked unit and all under it in the chart file's own format, and Add unit
JSON adds a file's unit under the picked one, if it is of the same mode. Keep this unit keeps a unit
and all under it in this browser, shown as a tile to add under any unit, and Keep this mark, on the
pad, keeps a device or a picture to wear again; Save kept units and Open kept units take the kept
units from one browser to another. Undo and Redo, or Ctrl+Z and Ctrl+Y outside a field of text, walk
through the chart's last 50 changes.

## Examples

The examples at the top of the page open finished charts, each in place of the chart there, and
each one's JSON link saves it as a chart JSON file. The fantasy mode has four, each in another
look: a Dwarf throng in a grudge ledger, an Orc and Goblin horde on the map of the Dwarf rangers who
saw it, an alliance of every friendly folk, illuminated, and a Dwarf muster cut in slate that shows
what makes a unit one's own: two clans in liveries of their own, each with its badge on every unit,
the hold's own crest, a guild that writes its echelon out in its own lettering, two flights of
gyrocopters that face one another, honours, a motto and deeds, and a device of the hold's own for
the keepers of its fire. The Imperial Guard mode has six, each in another look: a Cadian regiment on
Munitorum parchment, a Death Korps siege regiment on a trench map, an armoured regiment of Leman Russ and Rogal Dorn tanks
in NATO APP-6 colours, an Inquisition task force as a dossier, and a Space Marine Chapter in
gold and crimson: Chapter Command with the Librarius, Reclusiam and Apothecarion under it, the
veteran, battle, reserve and scout companies, the Armoury and the fleet; and a rifle regiment in
1940s typescript, its badge worn by each of its own units and on the sheet as its crest, and its
companies told apart by hatching. The Cadian, siege and armoured regiments are laid
out as regimental charts: the headquarters with the staff under it, battalions under Majors,
companies under Captains, platoons or tank squadrons under Lieutenants, and specialist companies,
such as repair and recovery, siege engineers or the tanks' support company, under the regiment
itself. Only each headquarters wears the staff, with the echelon of the formation it commands, and
the officers' own tanks and Chimeras are held by their battalions' and companies' HQs, so every
formation's strength adds up from them. The Cadian and the armoured regiment are organisational
charts; the siege regiment keeps its situation, with the times and places of its units. Those three have about forty units each, the Chapter about fifty, the muster and the typescript
regiment about a dozen, and the others about twenty, and they fill in most of the form, commanders included, so their files show nearly every
field's name and values.

Each example is a chart JSON file in `presets/`, listed in `src/presets.rs` under its name, which
the file is named after. `cargo test` opens every one: a key the form has no field for, an id its
mode does not have, a label too long for its field or with a letter the letterings cannot draw, a
figure that does not add up, units alike that wear different marks, a colour too faint to read, or
a chart too wide to fit a
window some 1220 pixels wide without scrolling fails the test.

## Run it

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
trunk serve     # http://localhost:8080
cargo test      # checks the renderer
cargo test gallery -- --ignored   # writes target/gallery.html and target/gallery40k.html (the artwork, and a chart in every look) and every example to target/examples/
cargo run --example outline_fonts  # outlines the fonts in fonts/ into src/typefaces.rs, after changing one
```

## Publish it

Push to `main`. The workflow in `.github/workflows/pages.yml` builds the site with Trunk and
deploys it to GitHub Pages (repository Settings, Pages, Source: GitHub Actions).

## Where things live

- `src/art.rs`: the artwork. Frames, icons, marks, and the pen, all as straight-line paths.
- `src/typefaces.rs`: the fantasy mode's carved capitals and the Imperial Guard's blackletter and
  block capitals, outlined in straight lines as well, by `examples/outline_fonts.rs` from the fonts
  in `fonts/`.
- `src/imperial.rs`: the Warhammer 40,000 mode's frames, icons, marks, echelons and chart looks.
- `src/symbol.rs`: the fantasy mode's standings, sizes and looks; turns a set of choices into an SVG,
  and a tree of them into a chart.
- `src/own.rs`: a unit's own devices: reads one as a field holds it, and makes one from a pasted SVG
  path or a traced picture.
- `src/main.rs`: wires the page to the renderer.
- `src/presets.rs` and `presets/`: the example charts, and the test that checks them.
- `index.html`: the page.

An unofficial fan-made tool with original artwork; not affiliated with or endorsed by Games Workshop.
The fantasy mode is lettered in Dwarven Stonecraft by rzy/SD. The Imperial Guard is lettered in
Velthoven Black by Creacy Studio and Blockletter by Sharkshock, both free for personal use.
