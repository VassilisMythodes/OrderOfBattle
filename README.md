# Order of Battle

Unit marks cut the Dwarf way. A browser tool that draws order-of-battle symbols for Dwarfs,
Manlings, Elves, Orcs and Goblins and saves them as SVG or PNG. It is modelled on the military
[unit symbol generator](https://spatialillusions.com/unitgenerator/) by Spatial Illusions, written
in Rust and compiled to WebAssembly.

## Run it

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
trunk serve     # http://localhost:8080
cargo test      # checks the renderer
cargo test gallery -- --ignored   # writes target/gallery.html: every frame in eight looks
```

## Publish it

Push to `main`. The workflow in `.github/workflows/pages.yml` builds the site with Trunk and
deploys it to GitHub Pages (repository Settings, Pages, Source: GitHub Actions).

## Where things live

- `src/art.rs`: the artwork. Frames, icons, marks and lettering, all as straight-line paths.
- `src/symbol.rs`: turns a set of choices into an SVG.
- `src/main.rs`: wires the page to the renderer.
- `index.html`: the page.

An unofficial fan-made tool with original artwork; not affiliated with or endorsed by Games Workshop.
