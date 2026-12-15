# Order of Battle

Unit marks cut the Dwarf way. A browser tool that draws order-of-battle symbols for Dwarfs,
Manlings, Elves, Orcs and Goblins and saves them as SVG or PNG. It is modelled on the military
[unit symbol generator](https://spatialillusions.com/unitgenerator/) by Spatial Illusions, written
in Rust and compiled to WebAssembly.

A second mode, Warhammer 40,000, draws the order of battle of an Imperial Guard army: NATO APP-6
style frames and unit icons alongside Imperial ones (Commissars, Enginseers, psykers, Ogryns, Titans
and more), frames by service for the Imperial looks, and fourteen looks for the whole chart, from a
NATO field manual and a 1940s typescript to Munitorum parchment and a green-phosphor dataslate. A
look can carry a title, a crest, a classification marking, a motto, a border and a wax seal, and a
unit attached to another, rather than its own, hangs from a dashed line. The tabs at the top switch
modes, each to a fresh chart.

Marks can be hung under one another to build an order-of-battle chart: add subordinates under any
unit, or siblings beside any unit but the top one, pick a unit in the chart to edit it in the same
form, and save the whole chart as SVG or PNG.
The address bar holds the whole chart, so its link reopens it.

## Run it

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
trunk serve     # http://localhost:8080
cargo test      # checks the renderer
cargo test gallery -- --ignored   # writes target/gallery.html (every frame in eight looks) and target/gallery40k.html
```

## Publish it

Push to `main`. The workflow in `.github/workflows/pages.yml` builds the site with Trunk and
deploys it to GitHub Pages (repository Settings, Pages, Source: GitHub Actions).

## Where things live

- `src/art.rs`: the artwork. Frames, icons, marks and lettering, all as straight-line paths.
- `src/imperial.rs`: the Warhammer 40,000 mode's frames, icons, marks, echelons and chart looks.
- `src/symbol.rs`: turns a set of choices into an SVG, and a tree of them into a chart.
- `src/main.rs`: wires the page to the renderer.
- `index.html`: the page.

An unofficial fan-made tool with original artwork; not affiliated with or endorsed by Games Workshop.
