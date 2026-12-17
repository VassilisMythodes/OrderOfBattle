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
and units alike in folk, type and wargear that wear different marks in their frames.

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

## Examples

The examples at the top of the page open finished charts, each in place of the chart there, and
each one's JSON link saves it as a chart JSON file. The fantasy mode has three, each in another
look: a Dwarf throng in a grudge ledger, an Orc and Goblin horde on the map of the Dwarf rangers who
saw it, and an alliance of every friendly folk, illuminated. The Imperial Guard mode has five, each
in another look: a Cadian regiment on Munitorum parchment, a
Death Korps siege regiment on a trench map, an armoured regiment of Leman Russ and Rogal Dorn tanks
in NATO APP-6 colours, an Inquisition task force as a dossier, and a Space Marine Chapter in
gold and crimson: Chapter Command with the Librarius, Reclusiam and Apothecarion under it, the
veteran, battle, reserve and scout companies, the Armoury and the fleet. The three regiments are laid
out as regimental charts: the headquarters with the staff under it, battalions under Majors,
companies under Captains, platoons or tank squadrons under Lieutenants, and specialist companies,
such as repair and recovery, siege engineers or the tanks' support company, under the regiment
itself. Only each headquarters wears the staff, with the echelon of the formation it commands, and
the officers' own tanks and Chimeras are held by their battalions' and companies' HQs, so every
formation's strength adds up from them. The Cadian and the armoured regiment are organisational
charts; the siege regiment keeps its situation, with the times and places of its units. Those three have about forty units each, the Chapter about fifty and the others about
twenty, and they fill in most of the form, commanders included, so their files show nearly every
field's name and values.

Each example is a chart JSON file in `presets/`, listed in `src/presets.rs` under its name, which
the file is named after. `cargo test` opens every one: a key the form has no field for, an id its
mode does not have, a label too long for its field or with a letter the letterings cannot draw, a
figure that does not add up, units alike that wear different marks, or a chart too wide to fit a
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
- `src/main.rs`: wires the page to the renderer.
- `src/presets.rs` and `presets/`: the example charts, and the test that checks them.
- `index.html`: the page.

An unofficial fan-made tool with original artwork; not affiliated with or endorsed by Games Workshop.
The fantasy mode is lettered in Dwarven Stonecraft by rzy/SD. The Imperial Guard is lettered in
Velthoven Black by Creacy Studio and Blockletter by Sharkshock, both free for personal use.
