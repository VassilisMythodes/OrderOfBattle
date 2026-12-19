# Ponytail audit

The whole repo, at commit `ba76665` (the version that is live), on 2026-12-19. This report changes no code.

The numbers come from three places: the test suite, the live site driven in headless Chrome 159 (Chrome without a window), and timing runs in a scratch copy of the repo.

**What this repo does:** It is a one-page web tool that draws order-of-battle charts: trees that show how an army is organised, for fantasy armies and for Warhammer 40,000. The code is Rust, compiled to WebAssembly (a program format that browsers run). There is no server: the chart is saved in the page address, and the library and pictures stay in the browser's own storage. GitHub Actions (GitHub's build service) tests, builds and publishes the site on every push to `main`.

**Load assumed:** One person in one browser tab, with charts like the ten shipped examples (12 to 53 units), up to the app's own limit of 500 units. There are no accounts and no shared data. So "load" here means big charts, fast typing and slow devices, not many users at once.

## Must fix

1. **A link with one wrong character opens an empty chart and says nothing** (`src/symbol.rs:L2170-2182`, `src/main.rs:L702-703`)
   - **What this is:** The link is the save file. When the page opens, `unpack` turns the packed text in the address back into the chart.
   - **Problem:** If the link is cut short, or has one extra character after it (a full stop, a bracket, a space), `unpack` returns nothing. The page then shows one empty fantasy unit and no message, even for a 40k chart, and the first edit writes over the address. Seen on the live site.
   - **Fix:** In `unpack`, stop reading at the first character that cannot be part of the code: `break` in place of `return String::new()` at `L2174`. And when the address starts with `#chart=` but unpacks to nothing, tell the user with `page.say(...)`. About four lines and one test line. The `break` was tried in a scratch copy: a trailing `.`, `)`, `,` or space then opens the whole chart, and the existing tests pass.
   - **If we skip it:** Someone opens a shared link, sees an empty chart and believes the work is gone. Example links are 1,700 to 3,100 characters long, which is easy to cut or to paste with a stray character.

## Should fix

2. **Every key press redraws the whole chart** (`src/main.rs:L133-145`, `L797-854`)
   - **What this is:** Typing in any field runs `draw()`. That redraws the unit, the whole chart, its key (the box that explains the symbols) and the list of issues.
   - **Problem:** One key press takes 0.14 to 0.19 seconds on the shipped fantasy examples on a fast desktop, 0.5 s at 250 units and 1.1 s at the 500-unit limit. With Chrome's 4x CPU slowdown, a rough stand-in for a phone, it took 0.4 to 1.7 s on the shipped examples.
   - **Fix:** On input, redraw only the edited unit at once (`page.mark()`), and redraw the chart from a short timer, about 120 ms after the last key, the way `later()` (`L1483-1486`) already delays the address. Let `save()` run a waiting redraw first, so downloads and Undo never use an old chart. About eight lines.
   - **If we skip it:** Typed letters appear late and pile up behind the redraws. On a phone, or with a big chart, the form is close to unusable.

3. **The key is drawn five times and four copies are thrown away** (`src/symbol.rs:L1984-1993`)
   - **What this is:** `chart()` tries five widths for the key and keeps the one that leaves the chart least tall.
   - **Problem:** Each try draws the whole key, letter by letter, but only its size is needed to choose. On the fantasy examples that is about 100 of the 135 ms of one redraw.
   - **Fix:** Give `Canvas` a "measure only" switch (it grows its box but writes nothing), measure the five widths with it, then draw the winner once. About 12 lines. Tried in a scratch copy: redraws are 30% to 48% faster, all ten examples come out the same byte for byte, and all tests pass.
   - **If we skip it:** Every redraw, page load and Undo does up to twice the work it needs.

4. **Nothing opens the built page before it goes live** (`.github/workflows/pages.yml:L26-28`, `src/main.rs`)
   - **What this is:** The build runs `cargo test`, builds the site and publishes it. `cargo test` checks the drawing code on the build machine, not the page in a browser.
   - **Problem:** `src/main.rs` is the 1,500 lines that tie the drawing code to the page: forms, link, files, storage, Undo. It has one test, and 94 `unwrap()` calls (an `unwrap()` stops the whole program when a value is missing). A slip there publishes a dead page under a green build.
   - **Fix:** Add one build step after `trunk build`. It serves `dist`, loads it in the Chrome that the build machine already has, and checks that the chart was drawn:

     ```yaml
     - name: Open the built page
       run: |
         python3 -m http.server 8000 -d dist &
         sleep 1
         google-chrome --headless=new --no-sandbox --virtual-time-budget=10000 --dump-dom http://localhost:8000/ > page.html
         grep -q 'name="unit"' page.html
     ```

     `name="unit"` is written only by the Rust code once it runs. The same Chrome command works on Windows against the live site. It was not run on the build machine.
   - **If we skip it:** The first to learn that a push broke the site is a visitor.

5. **Three fonts are published, and the right to do so is unclear** (`src/typefaces.rs`, `README.md:L193-194`, `examples/outline_fonts.rs:L18-32`)
   - **What this is:** `src/typefaces.rs` holds the letter shapes of three fonts: Velthoven Black, Blockletter and Dwarven Stonecraft. They are in the public repo and built into the public site.
   - **Problem:** The files that came with the first two say "free for personal use only" and ask for a paid licence, or a word with the maker, for commercial use. The third came with no licence file. A public site that anyone can use, and a public repo that hands out the shapes, may go past "personal use". This is a licence question, not a code bug, and this audit is not legal advice.
   - **Fix:** Ask the makers for permission in writing, or point `outline_fonts.rs` at fonts with an open licence (three paths) and run it again. Open fonts can live in the repo, so the README's font step would then work from a fresh clone; today it stops, because `fonts/` is not in the repo. Commit the waiting `.gitignore` change as well, so the font files cannot be added by mistake.
   - **If we skip it:** A font maker can ask GitHub to take the repo and the site down. Anyone who sells something made with the tool uses the fonts against their terms.

6. **A small link can still keep the browser busy for minutes** (`src/symbol.rs:L1050-1052`, `L1317-1329`, `L1827-1829`)
   - **What this is:** `MAX_UNITS` (500) is the guard against hostile links: its comment says that a link is not to be trusted. The key ends with a Strength table, where each formation (a unit that commands others) lists all the equipment under its command, kind by kind.
   - **Problem:** The limit counts units, not work, and nothing limits the kinds of equipment. A chain of 50 units, each commanding the next and each with nine kinds of its own (that fits the 48-letter field), takes 3.6 s to draw and makes a 33 MB picture; each doubling takes about five times longer, so 500 units take minutes. For scale: 500 units with every label full, and no equipment, opened in 15 s on a fast desktop.
   - **Fix:** Stop each formation's equipment list at about 40 kinds and end its row with "and more": a cap in `add` (`L1317-1329`) and one word in the table (`L1828`), about six lines. The shipped examples list 2 to 14 kinds, so none of them changes. Leave `MAX_UNITS` alone: lowering it would cut real charts.
   - **If we skip it:** Normal charts are far from this. But one crafted or careless link freezes the tab of whoever opens it, in an app that otherwise takes care to keep hostile links harmless.

7. **The build runs a downloaded program without checking it** (`.github/workflows/pages.yml:L8-11`, `L25`)
   - **What this is:** The build downloads Trunk (the tool that builds the site) with `curl` and unpacks it straight into the tools folder. The whole workflow holds the right to publish the site.
   - **Problem:** Nothing checks that the download is the file you expect. If that release file is ever swapped, its code runs in a job that holds `pages: write` and `id-token: write`, and can publish a changed site.
   - **Fix:** Save the file, check it with `sha256sum -c` against a checksum (a fingerprint of the file) written into the workflow, then unpack it. Move the two `write` lines from the top of the file into the `deploy` job, the only one that needs them. Three lines changed.
   - **If we skip it:** The chance is small. The cost would be a hostile page on your address.

8. **The README names 16 buttons that are no longer on the page** (`README.md:L56`, `L79`, `L93-95`, `L117-125`, `L131`)
   - **What this is:** The README is the long guide. The page's Help panel ends with a link to it.
   - **Problem:** The page's buttons were renamed and the README was not. It still says "Copy look", "Add twin", "Keep this unit", "Save chart JSON" and twelve more old names. The page says "Copy style", "Duplicate", "Save to library", "Save chart".
   - **Fix:** Put the page's labels into those lines. About 12 lines reworded, no code.
   - **If we skip it:** A reader who follows the guide cannot find the buttons it talks about.

9. **One colour rule is written twice** (`src/symbol.rs:L779-788`, `L1451-1459`)
   - **What this is:** `render` picks a unit's fill colour and ink colour from seven cases. `faint`, which warns about colours that are hard to tell apart, repeats the same seven cases.
   - **Problem:** The two must change together, and nothing notices when they do not: one case changed in `faint` in a scratch copy, and every test still passed. The warning would then judge colours that the chart does not use.
   - **Fix:** Move the `match` into one small function that returns `(fill, ink)` and call it from both. `faint` swaps `"none"` for the paper colour. About 8 lines less.
   - **If we skip it:** The next change to unit colours must be made twice. A miss gives wrong or missing contrast warnings.

## Nice to have

10. **Undo goes back 49 steps; the page says 50** (`src/main.rs:L1392`, `index.html:L195`, `README.md:L126`)
    - **What this is:** Undo keeps a list of the chart's past states. `UNDOS` (50) is how long that list may get.
    - **Problem:** The list counts the present state too. So Undo goes back 49 changes, not the 50 that the Help panel and the README promise.
    - **Fix:** `if links.len() > UNDOS + 1` at `L1392`. One line.
    - **If we skip it:** Nothing breaks. The page promises one step more than it gives.

11. **The shipped program is 15% bigger than it needs to be** (`index.html:L21`)
    - **What this is:** `data-wasm-opt="0"` tells Trunk not to run `wasm-opt`, a tool that makes the compiled program smaller. It has been there since the first commit, with no note on why.
    - **Problem:** In a scratch build the program is 765 KB with `"0"` and 649 KB with `"z"` (284 KB against 250 KB once compressed for the download). The page drew the same.
    - **Fix:** Change the attribute to `"z"`. Trunk fetches `wasm-opt` during the build; if that fails on the build machine, the build stops loudly and the attribute goes back.
    - **If we skip it:** Every first visit downloads about 34 KB more than it needs.

12. **Two finished planning files sit in the repo root** (`CUSTOMIZE.md`, `improvement.md:L1038`)
    - **What this is:** `CUSTOMIZE.md` (683 lines) and `improvement.md` (1,116 lines) are the work plans for two past rounds of changes. Every task box in them is ticked.
    - **Problem:** Nothing refers to `CUSTOMIZE.md`. Three code comments point at sections of `improvement.md` (`src/presets.rs:L278`, `style.css:L217`, `L346`), and its line 1038 publishes a folder path from the author's own computer.
    - **Fix:** `git rm CUSTOMIZE.md`; git history keeps it. Do the same for `improvement.md` if nobody works from it any more, and reword the three comments. If it stays, delete line 1038.
    - **If we skip it:** 1,800 lines that every new reader opens, only to learn that they are done.

13. **Six small pieces of code are written two or three times** (`src/main.rs`, `src/symbol.rs`)
    - **What this is:** Short runs of code that were copied where one shared function would do.
    - **Problem:** Each set must change together: where a branch of the tree ends (`main.rs:L629-631`, `symbol.rs:L1068`, `L2020`); taking the chart-wide fields out of the top unit (`main.rs:L113-117`, `L1420-1425`); the start of reading a chart file and a unit file (`L1218-1223`, `L1249-1254`); the two loops that open a file picker (`L254-259`, `L319-324`); writing a list to browser storage (`L1143-1148`, `L1350-1355`); and the line that draws a library tile (`L1153`, `L1365`).
    - **Fix:** One shared function for each. About 25 lines less in all. Do each one when that code is next touched, not as a project of its own.
    - **If we skip it:** A later fix lands in one copy and not in the other.

14. **One icon is shipped and never used** (`icons.svg:L26`)
    - **What this is:** `icons.svg` holds the small pictures on the buttons. The build copies all of it into the page.
    - **Problem:** The icon `i-warning` is used nowhere. A search of the whole repo finds only its own line and a mention in `improvement.md`.
    - **Fix:** Delete line 26.
    - **If we skip it:** About 230 wasted bytes on every page load. Harmless.

Ten smaller findings were left out: two more ways for a crafted link to ask for a very large drawing (barbed connecting lines between hundreds of units side by side; one stored picture named hundreds of times); a length limit written in two places with no test that compares them (`src/own.rs:L13` and `maxlength="1200"` in `index.html`); a JSON key spelled out twice in `src/presets.rs` where `src/main.rs` has a constant for it; two helpers in `src/main.rs` without a test (`branch`, `called`); a count of fantasy folk that differs between two lines of `index.html` (`L7`, `L139`); old button names in a few code comments; one comment on the wrong constant (`src/symbol.rs:L77`); two CSS rules that are each split in two; and a three-line helper in `src/imperial.rs` that `[t; 4]` replaces.

## Checked and found fine

- The test suite passes: 27 tests. Six more are picture galleries that run only on request.
- No way was found to put HTML or script into the page through a link, a chart file or the library. All text is drawn as shapes, colours and pictures are checked before use, and titles are escaped.
- Hostile and random input was thrown at the drawing code: every Unicode character, odd numbers, broken links, zip bombs (tiny links that unpack to something enormous), bad paths and 300,000 random SVG paths. Nothing that a link, a file or the library can carry made it crash, and the limits held (500 units, 4 MB for an unpacked link, the caps on pictures and paths).
- Save chart, then Open: all ten examples come back the same, byte for byte, and again after a reload. Undo and Redo give the right states.
- Pictures are stored once in the browser and come back on reload. A link opened in another browser shows no picture, as the Help panel says.
- PNG export works for all ten examples (about 2.5 s each) and at 253 units. At 500 units the page says that the chart is too large and points to SVG.
- No unused Rust code (the build gives no warnings), no unused CSS, and every dependency is used. No secrets in the repo.
- The marked shortcuts name their limits, and the shipped examples are far inside them: pictures are never cleared from browser storage; a picture is stored again in every unit that wears it; a JPEG has no see-through ground; accents are dropped in the lettering; thinning a pasted path is slow on a very long path.

**Verdict:** Healthy and carefully built. Fix 1 first, then 2 and 3 for typing speed, then add the page check in 4.

**Lean:** -717 lines, -0 dependencies possible. (-1,833 lines if `improvement.md` goes too.)

**Not checked:**
- `src/art.rs` and `src/imperial.rs` (the artwork tables; only their cross-references were checked, by script), `style.css` beyond unused rules, and most of the test half of `src/symbol.rs` (from `L2184`).
- Firefox, Safari and real phones. Only Chrome 159 on Windows was used, and the phone numbers are Chrome's CPU slowdown, not a device.
- Keyboard and screen-reader use (accessibility).
- The new build step in 4 and the `wasm-opt` change in 11 were not run on GitHub's build machine.
- The font terms were read from the files that came with the fonts. No legal check was made.
- No fix is applied. The ones for 1 (the `break`) and 3 were tried in a scratch copy only.
