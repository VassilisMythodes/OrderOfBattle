# Audit of 2026-12-28: what to fix, and how

**Status:** Done, all of it. 30 of the 31 patches went live on 2026-12-28 with pull request 21, and with
them six commits for what the check of the work found. Patch 19, D1 and D2 followed the same evening on
the branch `audit-open-items`. The questions in section 5 are answered. Nothing is left to do, so the
last commit of that branch deletes this file.

**What this repo does:** A web page that draws order-of-battle charts for fantasy armies and for
Warhammer 40,000, and family trees. It is written in Rust and runs in the browser as WebAssembly
(compiled code that a browser can run). There is no server: a chart is kept in the page address, in
files that the user saves, and in the browser's storage.

**Load assumed:** one person in one browser tab, charts of up to 500 units, and links and files that
may be damaged or made by a stranger.

**In short:** The app is healthy. Three bugs come first: saved library units can vanish (1), a short
link can freeze the tab (2), and a line break empties a name (3). After them come twelve medium
findings, one smaller fault, four clean-ups and eleven small corrections.

Every change below is written and tested. Part A explains it. Part B has the exact lines, as
patches. A patch is a list of lines to take out and to put in, in the form that git reads.

Written against commit `b25c3ab` on `main`. All line numbers are for that commit.

---

# Part A: the findings and the work

## 1. How to use this file

- **What to read:** Sections 3 and 5 are for the owner of the app. Sections 2, 4, 6 and 7 are for
  the AI session, and "you" there means the session. Nobody has to read Part B: the script in
  section 2 unpacks it.
- **To take one back,** use `git revert` on its commit, which has the heading of its patch in Part B
  as its message. The six mends come after the 30 patches. For 2, 4, 6, 14 and 15, take back the mend
  of that number first. For 20 take back D1 and 26 first, and for 29 take back D2 first. The others need
  nothing.
- The questions in section 5 were for the user, who answered them on 2026-12-28.

How the patches were tested before the work, all in a copy of the repository:

- Each patch alone (26 together with 20), then one after the other, with all tests after every step.
- All 31 together: **85 tests pass** (78 today and 7 new ones), and the release build (the finished
  page, as it is published) has no warnings.
- The built page in real Chrome and Firefox, the old one against the new one.
- This file: three agents followed it in fresh copies of the repository, two checked its facts, and
  two read it as the owner would.

## 2. What was done

**Done on 2026-12-28,** on the branch `audit-fixes`, from `main` at `d7978bd`:

1. The 30 patches, one commit each. All fitted as they stand in Part B. All 31 in order, and then 19
   taken back, gives the same files.
2. The gates in section 4.1, with the numbers given there. They are the same without 19.
3. The pictures, as in section 4.2: the same 22, 10 and 1 files.
4. Every row of section 4.3, in Chrome and in Firefox unless the row names one, with the result in
   the column After. The walk through four tabs, 60 drags on five tabs and all 24 examples gave the
   same page as before, also without 19. For 5, a page whose family trees were broken on purpose
   passed all tests, and the new step stopped it.
5. Four agents tried to prove the changes wrong, and four others tested what they reported. That
   left 11 faults. In four of them the page was worse than before the work. Ten are mended, in six
   more commits, and one is a known limit now (section 7: Back with full storage). Then 2 to 4 were
   done again, all but the page that was broken on purpose.

| No. | What the check found | Now |
| --- | --- | --- |
| 2 | **Worse than before:** a link of 58,000 letters, with one JPEG of 12,000 empty parts in 240 units, held the page for 22 seconds at the start and for 15 at every key. | 2 seconds, and a tenth of a second a key. The size is looked for in the first 64 parts only. |
| 2 | Images of 2000 by 2000 pixels passed. A JPEG of that size can have thousands of layers, and 20 of them took 11 seconds in Chrome and 21 in Firefox. | The limit is 160,000 pixels, the most that the page itself makes. |
| 2 | In Firefox, a PNG with a text ahead of its size passed with a false size. | Refused. |
| 4 | No message when the app stops while it reads a file that you chose. | The message comes. |
| 4 | An open Help or Library panel hid the message. | The message is on top. |
| 6 | The key didn't explain PERS in the strength "100 PERS, 4 tanks", and did for "40 TROOPERS". | It looks for the word. |
| 14 | The new test didn't notice when the key had the wrong picture beside a name. | It does, in seven ways that were tried. |
| 15 | **Worse than before:** stacked units that state the same strength got the total calculated under them, for example "4 units, 40+ PERS" for four units of 120. | "4 units, 480 PERS" |
| 15 | Without a strength under them, the label still counted symbols: "2 × 240 PERS" for four units of 120. | "4 units, 480 PERS" |
| 24 | **Worse than before:** a family tree with several top persons got the advice meant for charts. | "This file is a family tree. Open it on the Family tree tab." |

**Done the same evening,** on the branch `audit-open-items`, from `main` at `3a1eb98`: 19, D1 and D2, one
commit each. All three fitted as they stand in Part B.

1. The gates in section 4.1, with the numbers given there.
2. For 19 its row in section 4.3, on the page from `main` and on the new one: the walk through four tabs,
   60 drags on five tabs, all 24 examples, attached units, photos, and copying a unit and its look. Then
   what that row doesn't name: adding a file of four units, the arrow keys from a hidden unit type,
   drops on the deployment chart, and the messages on the Opposition tab. No difference in Chrome or in
   Firefox, and no error in the console.
3. The walk had never pressed Override, as its chart shows no such button. That is tested now, on both
   pages and in both browsers, with the same result.
4. An agent compared every place that 19 changes with the code before it, and found no difference. A second
   one checked the branch and this file. It found a wrong number of examples (36, now 24), the untested
   copying, and that 20 and 29 can't be taken back as section 1 said. All of it is put right.

To take the patches out of this file, run this in the folder of the repository, in Git Bash on Windows:

```bash
mkdir -p target/audit
tr -d '\r' < AUDIT.md | awk '
  /^### Patch /  { n = $3; sub(":", "", n); t = $0; sub(/^### Patch [^:]*: /, "", t); print t > ("target/audit/" n ".msg") }
  /^~~~diff$/    { on = 1; next }
  /^~~~$/        { on = 0 }
  on             { print > ("target/audit/" n ".patch") }'
```

## 3. The findings at a glance

`+` and `-` are the lines that the patch puts in and takes out, tests included.

| No. | Group | Finding | Files | + | - | Done |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | Must | Saved units and drawings can vanish from the library after Back | `index.html`, `main.rs` | 3 | 2 | [x] |
| 2 | Must | A short link can freeze the browser tab | `lineage.rs`, `symbol.rs` | 60 | 26 | [x] |
| 3 | Must | A line break in a name empties the field | `main.rs` | 3 | 1 | [x] |
| 4 | Should | The page says nothing when the app doesn't start, or stops | `index.html`, `presets.rs` | 9 | 0 | [x] |
| 5 | Should | The deploy check opens only the Fantasy tab | `pages.yml` | 4 | 2 | [x] |
| 6 | Should | The key is wrong about "PERS" | `symbol.rs` | 14 | 3 | [x] |
| 7 | Should | Names in the key and Echelon names are cut at 120 letters | `index.html` | 2 | 2 | [x] |
| 8 | Should | Help says that the library moves to another browser, but drawings stay behind | `README.md`, `index.html` | 3 | 2 | [x] |
| 9 | Should | Typing lags on family trees with photos | `main.rs` | 6 | 1 | [x] |
| 10 | Should | The Fantasy and 40K tabs start more slowly than they need to | `main.rs` | 2 | 0 | [x] |
| 11 | Should | Charts with many photos redraw more slowly than they need to | `symbol.rs` | 9 | 6 | [x] |
| 12 | Should | No test would notice if a link could put code into the page | `symbol.rs` | 7 | 0 | [x] |
| 13 | Should | Seven rules of the chart have no test | `symbol.rs` | 19 | 0 | [x] |
| 14 | Should | Sixteen mistakes in a family tree would pass every test | `lineage.rs` | 46 | 1 | [x] |
| 15 | Should | The chart counts three identical units as one | `symbol.rs` | 36 | 10 | [x] |
| 16 | Nice | A person in no group can look like a member of a group | `index.html`, `lineage.rs` | 8 | 3 | [x] |
| 17 | Nice | The search for the place of the key is written twice | `lineage.rs`, `symbol.rs` | 22 | 34 | [x] |
| 18 | Nice | A piece of the tree code never runs | `lineage.rs`, `packs.rs` | 1 | 5 | [x] |
| 19 | Nice | `src/main.rs` writes the same small steps again and again | `main.rs` | 43 | 59 | [x] |
| 20 | Nice | The drawing pad and the Image section are written twice in the page | `index.html`, `main.rs`, `presets.rs`, `style.css` | 16 | 28 | [x] |
| 21 | Small | Help: PNG size | `index.html` | 2 | 2 | [x] |
| 22 | Small | Message: file too large | `main.rs` | 1 | 1 | [x] |
| 23 | Small | Messages: storage full | `main.rs` | 2 | 2 | [x] |
| 24 | Small | Message: several top units | `main.rs` | 1 | 1 | [x] |
| 25 | Small | Dimmed buttons in high contrast | `style.css` | 1 | 0 | [x] |
| 26 | Small | Role of the drawing pad | `index.html` | 1 | 1 | [x] |
| 27 | Small | Tests of pasted paths and traces | `own.rs` | 16 | 0 | [x] |
| 28 | Small | README: fonts | `README.md` | 2 | 1 | [x] |
| 29 | Small | README: three lines | `README.md` | 3 | 3 | [x] |
| 30 | Small | Comments: `shortcut:` | `main.rs`, `own.rs`, `symbol.rs` | 9 | 9 | [x] |
| 31 | Small | Six clippy warnings | `lineage.rs`, `main.rs`, `own.rs`, `symbol.rs` | 6 | 6 | [x] |
| | | All 31 | | 357 | 211 | |
| | | The mends (section 2) | `index.html`, `lineage.rs`, `main.rs`, `symbol.rs` | 50 | 23 | |

### Must fix

#### 1. Saved units and drawings can vanish from the library after Back
`index.html:25`, `src/main.rs:254-264`

- **What this is:** Save to library writes the whole list that the page has in memory into the
  browser's storage.
- **Problem:** Firefox keeps a page in memory when you leave it, and shows that same page on Back.
  Its list is out of date by then, and its next save writes the old list over the newer one.
- **Case:** Save unit One. Press New chart and save unit Two. Press Back and save unit Three. The
  library now holds One and Three. Two is gone, without a message. Saved drawings are lost in the
  same way.
- **Fix:** A page that comes back from memory reads both lists again. One attribute in `index.html`
  is enough, because the page already does this when another tab changes the library.
- **Tried:** In Firefox all three units and all three drawings are there at the end. Chrome lost
  nothing, before or after, whether it loaded the page afresh or brought it back from memory.
- **If we skip it:** People who use Back lose saved units and never learn why.

#### 2. A short link can freeze the browser tab
`src/symbol.rs:395-433`

- **What this is:** A unit can have an image. The page keeps images out of the links that it makes,
  but it still reads them from a link or a file that somebody else made. `picture` decides which
  texts count as images. It checks the letters and the length.
- **Problem:** It doesn't check the size in pixels. A WebP image of 16,383 by 16,383 pixels in one
  colour fits into 75 letters, and the browser needs about a gigabyte of memory to unpack it.
- **Case:** A link of 299 letters with 20 such images. It is so short because links are packed, as
  in a zip file. Chrome drew nothing for 13 seconds and more, and Firefox for more than a minute.
  With 20 normal images it takes a quarter of a second.
- **Fix:** Refuse an image of more than 4 million pixels, and a file whose size can't be read. After
  the check the limit is 160,000 pixels, the most that the page itself makes (section 2).
- **Don't shorten it:** A browser goes by the content of a file and not by the name of its kind. A
  first, shorter fix was fooled by a GIF called PNG (14 seconds) and by a JPEG with a long comment
  ahead of its size (7 seconds).
- **Side effect:** A GIF, a BMP, a damaged JPEG or a larger image that somebody typed into a file by
  hand is no longer drawn. The page never writes such images. Many tests used `AAAA` as an image. It isn't one
  now, so they use the start of a real PNG.
- **Tried:** New test `large_pictures_are_refused`. The same link is drawn in half a second or less,
  without the images. PNG, JPEG and WebP images made by Chrome and by Firefox are still drawn.
- **If we skip it:** Anyone can post a link that hangs the tab of the person who opens it.

#### 3. A line break in a name empties the field
`src/main.rs:1002`

- **What this is:** `fill` puts the values of a link or a file into the form.
- **Problem:** A field of one line drops line breaks. `fill` then sees that the field doesn't hold
  what it was given, takes the value for a wrong one, and empties the field.
- **Case:** Open the page with `#name=1st%0ABattalion`. The Designation is empty. This happens in 17
  fields of a unit and in 4 of a person, mostly with files made by hand or by another program.
- **Fix:** In fields of one line, a line break becomes a space.
- **Tried:** Chrome and Firefox now show "1st Battalion". The large fields, such as Notes, keep
  their line breaks.
- **If we skip it:** Names vanish from such charts without a message, and the next save makes it
  final.

### Should fix

#### 4. The page says nothing when the app doesn't start, or stops
`index.html:22`, `src/presets.rs:426`

- **What this is:** The Rust program runs the whole page. If its file doesn't load, or if it stops
  with an error, no code is left that could show a message.
- **Problem:** The page still looks normal, but the buttons do nothing and nothing more is saved.
- **Case:** Block the `.wasm` file (the compiled program). The page appears, no button works, and
  nothing says why. This can happen for some minutes after each publish, while a browser still has
  the old page: the file names change every time. After a forced stop, two names typed into the form
  never reached the address.
- **Fix:** A small script in `index.html` that shows one message. It must not contain the text
  `data-ready`, because the deploy (the job on GitHub that publishes the page) looks for that text
  in the page as proof that the program started (see 5). A new line in the tests watches this.
- **Tried:** The message appears in both cases, in Chrome and in Firefox. Clicked away, it comes
  back at the next change that fails.
- **If we skip it:** Somebody can work for an hour in a page that saves nothing.

#### 5. The deploy check opens only the Fantasy tab
`.github/workflows/pages.yml:37-42`

- **What this is:** Before GitHub publishes the page, it opens the built page once and checks that
  it starts.
- **Problem:** It opens only the first tab. The Family tree tab uses other forms and runs through
  other code.
- **Case:** I took one check out of `Page::sift`. All 78 tests passed and the Fantasy tab started,
  but all three kinds of family tree were dead. The page would have been published.
- **Fix:** Open all six: Fantasy, 40K, Opposition and the three kinds of family tree.
- **Tried:** With Chrome on this machine. A good page passes in about ten seconds. A page with one
  dead tab stops the step with "The tab 'tree-40k' does not start". It hasn't run on GitHub yet.
- **If we skip it:** A mistake in the family tree code can go live.

#### 6. The key is wrong about "PERS"
`src/symbol.rs:2620-2621` and `2730`

- **What this is:** PERS means personnel under command. The key of a chart explains it.
- **Problem:** The entry is missing when only the strength table says PERS. It is there when nothing
  on the chart says it.
- **Case:** A unit with labels, Strength `4 tanks` and HQ personnel 12, and one subordinate: the
  table says "12 PERS" and the key doesn't explain it. A unit without labels and with Strength 100:
  PERS stands nowhere, and the key lists it.
- **Fix:** The key lists PERS only if the strength table or a label on the chart says it. Two
  conditions change in `legend`, the code that makes the key.
- **Tried:** New test `the_key_explains_pers_where_it_stands`. Of 3,000 random charts, 43 lacked the
  entry and 352 had it for nothing. After the fix there were none of either.
- **If we skip it:** Some charts have a word that nobody explains, or an entry that points at
  nothing.

#### 7. Names in the key and Echelon names are cut at 120 letters
`index.html:577` and `index.html:116`

- **What this is:** Two settings that give lines, marks and echelons other names, for example
  `company=Clan`.
- **Problem:** Both fields stop at 120 letters. The ten names for a tree need about 190. For the 13
  echelons of 40K, the fixed words and signs alone need 124.
- **Case:** Enter a name for each of the 13 echelons (237 letters). The field keeps 120 and ends
  with `regiment=Cha`. The regiment is then called "Cha", and the last names are lost without a
  message.
- **Fix:** 600 and 750 letters. That is room for names of 48 letters each, the most that is drawn.
- **Tried:** Chrome and Firefox keep everything, also after a reload.
- **If we skip it:** Nobody can rename all echelons.

#### 8. Help says that the library moves to another browser, but drawings stay behind
`index.html:261`, `README.md:424`

- **What this is:** Units and drawings are both saved with a button named Save to library. Export
  library writes a file that you can take to another browser.
- **Problem:** The file has only the units. Help says "move your library to another browser".
- **Case:** Save a drawing and press Export library. The drawing isn't in the file.
- **Fix:** Say so in Help and in the README.
- **If we skip it:** Somebody changes computers and loses up to 40 drawings.

#### 9. Typing lags on family trees with photos
`src/main.rs:1294`

- **What this is:** At every key, the page draws the selected person again.
- **Problem:** To find the colour of that person's group it reads all persons of the tree, with
  their photos.
- **Case:** 60 persons with 59 photos: every key takes about 30 milliseconds on a fast desktop, in
  Chrome and in Firefox.
- **Fix:** Leave out the photos of the other persons. A group's colour doesn't depend on them.
- **Tried:** 1 to 4 milliseconds a key in both browsers, and the same picture.
- **If we skip it:** Typing feels sticky on slow computers. I didn't measure a phone.

#### 10. The Fantasy and 40K tabs start more slowly than they need to
`src/main.rs:174`

- **What this is:** Each of these tabs has some 900 tiles for unit types and shows one category of
  them.
- **Problem:** At the start, the page reads the form while all tiles still show. The browser has to
  place every one of them, and most are hidden right after that.
- **Case:** In Chrome, from opening the page to ready: 275 ms on Fantasy and 293 ms on 40K. On a
  computer four times slower: 2.1 seconds.
- **Fix:** Hide the tiles first. One line.
- **Tried:** 191 and 182 ms in Chrome. On the slow computer 1.6 and 1.3 seconds. Firefox starts as
  fast as before.
- **If we skip it:** In Chrome, every start takes a tenth of a second longer on a desktop, and half
  a second or more on a computer four times slower.

#### 11. Charts with many photos redraw more slowly than they need to
`src/symbol.rs:3334-3350`

- **What this is:** `unescape` turns the text of a link back into plain text. For example, `%20` is
  a space.
- **Problem:** At every letter it works out whether the next two letters are such a code, even if
  the letter is no `%`. One photo has some 54,000 letters.
- **Case:** 60 units with a photo each: a redraw takes about 145 ms.
- **Fix:** Look at the next two letters only after a `%`.
- **Tried:** 95 ms and the same picture. The test `fields_are_read_as_a_browser_reads_them` covers
  the rule already.
- **If we skip it:** A third of the time is wasted at every change of such a chart.

#### 12. No test would notice if a link could put code into the page
`src/symbol.rs:377-390`

- **What this is:** Colours and names from a link are written into the drawing. `hex` lets only real
  colours through. `esc` replaces the quotation mark, so that a name can't end the place where it
  stands and add code after it.
- **Problem:** Both are right today, but no test fails if one of them breaks.
- **Case:** I let `hex` accept any six characters, and then let `esc` keep the quotation mark. All
  78 tests passed both times.
- **Fix:** One short test, `attributes_can_not_be_ended`.
- **If we skip it:** One careless edit could open the page to hostile links, and nobody would see
  it.

#### 13. Seven rules of the chart have no test
`src/symbol.rs:1870`, `2277`, `2287`, `2634`, `2717`, `2722` and `3033`

- **What this is:** Rules about the key, about totals that don't add up, about stacks and about the
  edge of the picture.
- **Problem:** Each of them can break, and all tests still pass.
- **Case:** All seven are right today. I broke each one alone, at lines 2277, 2287, 1870, 2634,
  2722, 2717 and 3033, in this order. (At 3033, put `m` in place of the whole `m.min(s - 6.0)`.)
  This is what then went wrong, and no test failed:
  1. An estimate such as `100?` was reported as a wrong total.
  2. Equipment that no subordinate has wasn't reported.
  3. A friend and a foe were drawn as one stack in black and white.
  4. The key didn't tell a friend from a foe.
  5. The key left out the line of a detached unit.
  6. The key explained movement where the chart doesn't show it.
  7. The line down a column of units was cut off at the left edge.
- **Fix:** One test, `small_rules_hold`.
- **Tried:** It passes today and fails for each of the seven.
- **If we skip it:** The next change to the key or the stacks can break one of them unseen.

#### 14. Sixteen mistakes in a family tree would pass every test
`src/lineage.rs:861`, `974` and `1178` (tests)

- **What this is:** A tree has to say what its fields say. An uncertain person has a dashed frame, a
  disowned one is crossed out, and each entry of the key stands beside the right symbol.
- **Problem:** The tests check that nothing overlaps and that everything is there. They don't check
  that it is the right thing.
- **Case:** I made sixteen such mistakes, one at a time. Among them: no dashed frame, an image that
  isn't drawn, every icon in the key is the first one, partners numbered in the wrong order, and an
  adopted child joined by a plain line because its brothers and sisters are. To break these five,
  see lines 287, 320, 498, 594 and 582, in this order.
- **Fix:** Two tests look closer, and one is new: `the_picture_says_what_the_fields_say`.
- **Tried:** They pass today, and each of the sixteen mistakes now fails at least one test.
- **If we skip it:** A tree or its key can say something false after an edit, and no test tells.

#### 15. The chart counts three identical units as one
`src/symbol.rs:1529`, `1855`, `1889`, `1903-1918` and `2080`

- **What this is:** Identical units lets one symbol stand for up to four units. The app says in
  three places how many units there are: in the title and the file name of an exported chart, in the
  label of stacked units, and under a collapsed unit.
- **Problem:** Each of them counts such a symbol as one unit. The totals and the Opposition tab
  count every unit.
- **Case:** Unit A with a subordinate B, Identical units 3, is exported as
  `dwarf-a-order-of-battle-2-units.svg`. It has 4 units. Two stacked subordinates, each with
  Identical units 2, are drawn as four frames with the label "2 units, 60 PERS", or "2 × 40 PERS" if
  they are equally strong. Six of the bundled examples state too few in their title: Grand Alliance
  says 50 and has 53.
- **Fix:** Count as the Opposition tab does, in all three places.
- **Side effect:** The suggested file name of such a chart changes.
- **If the number is meant to count symbols:** leave patch 15 out, and say so in the comment above
  `describe_chart`.
- **Tried:** New test `the_title_counts_identical_units`. On 8,000 random charts the title now
  agrees with a second, separate count, and so do the other two places on 12,000.
- **If we skip it:** Two parts of the app give two numbers for one chart.

### Nice to have

#### 16. A person in no group can look like a member of a group
`src/lineage.rs:665`, `index.html:348`

- **What this is:** The colour of a frame shows a person's group. The page lists an issue when two
  groups have the same colour.
- **Problem:** It says nothing when a person in no group has the colour of a group.
- **Case:** Aldo is in group Brand and Falk in none. Set both to Custom colour and leave the colour
  as it is. Both frames now have the colour that the key calls "Brand".
- **Fix:** List it as an issue, and say so in Help.
- **If we skip it:** A reader takes a retainer for a member of the house.

#### 17. The search for the place of the key is written twice
`src/symbol.rs:2910-2917` and `3039-3057`, `src/lineage.rs:607-623`

- **What this is:** The page tries five widths for the key and takes the one that leaves the picture
  least tall.
- **Problem:** Charts and trees each have a copy of this search. Whoever changes one must remember
  the other.
- **Fix:** One function, `place`, does the search for charts and for trees.
- **Tried:** 1,800 random charts and 2,400 random trees are the same as before, byte for byte.
- **If we skip it:** One day the two copies differ.

#### 18. A piece of the tree code never runs
`src/lineage.rs:282-286`

- **What this is:** Five lines that fill a frame whose outline has gaps.
- **Problem:** No frame on the Family tree tab has gaps, so the lines never run.
- **Fix:** Delete them. A new line in the test `every_picture_is_the_one_looked_up` fails if such a
  frame is ever offered there.
- **If we skip it:** Five lines to read that do nothing.

#### 19. `src/main.rs` writes the same small steps again and again
`src/main.rs:224-2216`, 29 places

- **What this is:** Finding out what was clicked, reading its number, and drawing the chart again
  after a change.
- **Problem:** Each is written out in several places. Five lookups also have a branch for "not on
  the page", though the test `every_hook_is_on_the_page` makes sure that the element is there.
- **Fix:** Write each step once and use it everywhere. Two small functions are new, `target` and
  `number`. One does more than before: `changed` takes a range of units, so that adding units and
  filling a template use it too. One that only passed its values on is deleted, `attached`.
- **Tried:** I walked through four tabs on the old page and on the new one, in both browsers, and
  compared the page after every step, and after 60 drags on five tabs. There was no difference.
- **If we skip it:** Nothing breaks. There are 16 more lines to read.

#### 20. The drawing pad and the Image section are written twice in the page
`index.html:429-439`, `536-548`, `602-612` and `651-663`

- **What this is:** The forms for a unit and for a person both have a drawing pad and an Image
  section.
- **Problem:** The two copies are the same but for two sentences, and must be changed together.
- **Fix:** Keep one copy. The Family tree tab takes it into the form of a person when it opens. The
  two sentences that differ are given with `data-t`, which the page uses for this already.
- **Tried:** Texts, order, sizes and behaviour are the same as before, in both browsers. The test
  that reads the page follows.
- **If we skip it:** One day a button is right on one tab and wrong on the other.

### Eleven small corrections

| No. | Where | What is wrong | What the patch does |
| --- | --- | --- | --- |
| 21 | `index.html:269`, `357` | Help says that a PNG has four times the export size. Large charts get less: Grand Alliance gets 2.2 times. | "up to four times that resolution, less if the picture is large" |
| 22 | `src/main.rs:70` | A chart file with many photos can't open when the browser's storage is full. The message says only "This file is too large to open." | Names that cause as well. |
| 23 | `src/main.rs:2043`, `2293` | With full storage, the page says "Your library will be lost". Only the changes are lost. | "Changes to your library will be lost" and the same for drawings. |
| 24 | `src/main.rs:2272` | Import library with a chart that has several top units says that the file has no new units. | Says that such a chart can't be imported, and what to do. |
| 25 | `style.css:414` | In the high-contrast mode of Windows, buttons that do nothing look like buttons that work. | One line: their text gets the colour that the theme has for disabled text. |
| 26 | `index.html:536`, `651` | The drawing pad has a name for screen readers but no role (what kind of thing it is), so the name may not be read out. | Adds `role="group"`. Needs patch 20. Without 20, add it by hand in both places. |
| 27 | `src/own.rs`, tests. The rules are at lines 149, 365, 391 and 447 (two). | Five rules for pasted paths and traced images have no test: the limit on shapes, curves after a `Z`, an `S` after a `Q`, the limit between light and dark, and the weight of each colour. | New test `import_and_trace_keep_their_rules`. It fails for each of the five. |
| 28 | `README.md:561` | The README names a command that needs font files. They aren't in the repository, so it stops in every fresh copy. | Says so, and where to put them. |
| 29 | `README.md:298`, `543`, `574` | Three lines are out of date: chart files open on the Opposition tab too, the gallery command writes four more files, and `style.css` and `icons.svg` aren't listed. | Corrects them. |
| 30 | `src/main.rs:32`, `2066`; `src/own.rs:20`, `23`, `442`; `src/symbol.rs:28`, `2543`, `3352`, `3405` | Nine comments on known limits start with an old word, `ponytail:`. The other ones say `shortcut:`. One names `Grid::bend` and doesn't say that this function is in `examples/outline_fonts.rs`. | The same word everywhere, and the name of that file. |
| 31 | `src/lineage.rs:72`; `src/own.rs:44`, `411`, `419`; `src/symbol.rs:6123`; `src/main.rs:2471` | Six warnings of clippy, the tool that looks for common mistakes in Rust. | They are gone. |

## 4. Gates and checks

### 4.1 Gates: all must pass

```bash
export NO_COLOR=true CARGO_PROFILE_TEST_OPT_LEVEL=1
cargo test                                          # 85 passed, 0 failed, 8 ignored
cargo clippy --all-targets                          # no new ones: 4 for the program (8 today), 8 for its tests (14 today), 1 for the example outline_fonts (1 today)
trunk build --release --public-url ./               # no warnings
grep -c data-ready dist/index.html                  # must print 0. grep then ends with exit code 1, and that is right here
```

If you leave patches out: 2, 6, 12, 13, 14, 15 and 27 add one test each to the 78 of today.

### 4.2 The pictures: old against new

`cargo test gallery -- --ignored` writes 33 files into `target/`: every example, and pages with all
the artwork. Run it in a copy of the old code and on the branch, and compare all but the titles:

```bash
git worktree add --detach ../oob-old b25c3ab
(cd ../oob-old && cargo test gallery -- --ignored) && cargo test gallery -- --ignored
for f in $(cd ../oob-old/target && ls *.html examples/*); do
  for t in ../oob-old/target target; do tr '<' '\n' < $t/$f | grep -av '^title>' | cksum; done | uniq | wc -l | grep -q 1 || echo "differs: $f"
done                        # half a minute. Prints: differs: tree-gallery.html
```

This is what I got, and nothing else may differ:

- 22 files are the same, byte for byte.
- 10 files differ only in the number of units in their titles (finding 15): the examples
  `death-guard-vectorium`, `grand-alliance`, `hostile-ork-waaagh`, `karaz-a-karak-and-karak-kadrin`,
  `ogre-host-of-four-tribes` and `skaven-warlord-clan`, the picture `comparison`, which shows two
  examples side by side, and the pages `gallery.html`, `own-heraldry.html` and `own-words.html`.
- `tree-gallery.html` has one more issue in its text (finding 16). Four sample images in it hold the
  start of a real PNG and no longer `AAAA` (finding 2). Their place and size are the same, and so is
  all the rest.

### 4.3 In a real browser

Build the page, and serve `dist` with `python -m http.server <a free port> -d dist`. For the old
page, run `trunk build --release --public-url ./` in `../oob-old` too (section 4.2), and serve its
`dist` on another port. Do each row in Chrome and in Firefox, unless it names one. The times are
from my computer: compare old with new on yours.

| For | Steps | Before | After |
| --- | --- | --- | --- |
| 1 | Firefox only. Designation One, Save to library. New chart. Two, Save to library. Back. Three, Save to library. Open Library. Then the same with three drawings on the drawing pad. | One, Three | One, Two, Three |
| 2 | Make a file with `bomb.mjs` (below), and open it with Open… | The tab hangs for 13 seconds or more | Drawn in half a second or less, without images |
| 2 | Choose a PNG, a JPEG and a WebP photo with Choose image… | Drawn | Drawn |
| 3 | Open the page with `#name=1st%0ABattalion` | Designation is empty | "1st Battalion" |
| 4 | In a copy of `dist`, delete the `.wasm` file and open the page | No message | "The app couldn't start, or it has stopped working…" |
| 4 | In the console: `document.getElementById('hint-count').remove()`. Then type a Designation. | No message | The same message |
| 5 | Chrome only. Put the lines of the step "Open the built page" of `pages.yml` into a file and run it with `bash`, once with a good `dist` and once without the `.wasm` file. Read the notes under this table first. | Opens one tab | Opens six. Without the `.wasm` file it stops with "The tab '' does not start" |
| 6 | Unit with Show labels, Strength `4 tanks` and HQ personnel 12, one subordinate, Show key. Look at the picture: its words are drawn as shapes, so a search doesn't find them. | The table says "12 PERS", and the key doesn't explain it | The key has "PERS: personnel under command" |
| 7 | 40K, More settings, Echelon names: paste the 13 names under this table (237 letters). Reload. | 120 letters | 237 letters |
| 9 | Make a file with `node photos.mjs tree 59 > tree.json` (below). Open the Family tree tab, and open the file with Open…. Paste the timer under this table into the console, a few times. | 20 to 40 ms a key | 1 to 4 ms a key |
| 10 | Chrome only. In a copy of each `dist`, old and new, put the script under this table right after `<head>` in `index.html`. Open the old and the new page in turns, 7 times each, while nothing else runs. Take the middle number of each in the console. | Fantasy 275 ms, 40K 293 ms | 191 ms, 182 ms |
| 11 | Chrome only. Make a file with `node photos.mjs fantasy 60 > chart.json` and open it with Open…. In the console: `new PerformanceObserver(l => l.getEntries().forEach(e => console.log(e.duration))).observe({ type: 'longtask' })`. Change the Designation. Each change prints two numbers: read the first one, the redraw. | About 145 ms | A third less |
| 15 | Open `#name=A&sub=1&name=B&stack=3`, Export SVG | `…-2-units.svg` | `…-4-units.svg` |
| 15 | Open `#name=A&stacksubs=1&sub=1&name=B&stack=2&count=10&labels=1&sub=1&name=C&stack=2&count=20&labels=1`, and look at the picture | "2 units, 60 PERS" | "4 units, 60 PERS" |
| 16 | Family tree: Name Aldo, House or clan Brand, and set Colour to Custom colour. Add child. Name Falk, empty House or clan, and set Colour to Custom colour. | No issue | "Falk: this person is in no group, but has the colour of Brand." |
| 19, 20 | On Fantasy, 40K, Family tree and Free-form: draw on the pad, save the drawing, use it, delete it. Add, move, drag, copy, delete, undo and redo, with the buttons and the keys. Choose and remove an image. Open an example. On Fantasy and 40K also: set Attached to, save a unit to the library, add it, delete it, override a total, start from a template. On the two trees also: change Placed under. | Works | The same, and no error in the console |
| 25 | Chrome, developer tools, Rendering, forced colours: compare Redo and Undo after one change | Same colour | Redo has the colour for disabled text: green on a dark page, dark red on a light one |

**Row 2,** the file. Every image is a little different, because a browser unpacks the same image
only once.

```js
// node bomb.mjs > bomb.json
const pics = Array.from({ length: 20 }, (_, i) => {
  const b = Buffer.from('UklGRh4AAABXRUJQVlA4TBEAAAAvAAAAAAfQ//73v/+BiOh/AAA=', 'base64');
  b.writeUInt32LE(((b.readUInt32LE(21) & 0xF0000000) | 16382 | ((16382 - i) << 14)) >>> 0, 21);
  return 'data:image/webp;base64,' + b.toString('base64');
});
console.log(JSON.stringify({ mode: 'fantasy', unit: { name: 'Top', subordinates: pics.map((image, i) => ({ name: 'U' + i, image })) } }));
```

**Row 5.** Add `--user-data-dir=<a new empty folder>` to the Chrome command, so that it never uses
the user's profile. Use another port for the second run: on Windows two servers can share a port,
and the first one answers. On Windows, write the path of Chrome for `google-chrome` and `python` for
`python3`. Afterwards stop both servers and delete `page.html`.

**Row 7,** the names:

```text
team=Fireteam, squad=Kill team, section=Demi-squad, platoon=Lance, company=Company, battalion=Demi-chapter, regiment=Chapter, brigade=Battle group, division=Crusade, corps=Host, army=Grand army, armygroup=Crusade force, theatre=Segmentum
```

**Row 9,** the timer. In Firefox use a new profile for the old and for the new page: there is room
for only one such file.

```js
{ const f = document.querySelector('#mark [name=name]'), a = performance.now(); f.value += 'x'; f.dispatchEvent(new Event('input', { bubbles: true })); console.log(performance.now() - a); }
```

**Row 10,** the script:

```html
<script>new MutationObserver((_, o) => { if (document.body?.hasAttribute('data-ready')) { o.disconnect(); console.log('ready', Math.round(performance.now())); } }).observe(document, { subtree: true, childList: true, attributes: true })</script>
```

**Rows 9 and 11,** a file with many photos:

```js
// node photos.mjs tree 59 > tree.json      node photos.mjs fantasy 60 > chart.json
import { randomBytes } from 'node:crypto';
import { crc32, deflateSync } from 'node:zlib';
const [mode, n] = process.argv.slice(2);
const u32 = v => { const b = Buffer.alloc(4); b.writeUInt32BE(v); return b; };
const chunk = (type, data) => { const body = Buffer.concat([Buffer.from(type), data]); return Buffer.concat([u32(data.length), body, u32(crc32(body))]); };
const photo = () => 'data:image/png;base64,' + Buffer.concat([Buffer.from('89504e470d0a1a0a', 'hex'),
  chunk('IHDR', Buffer.concat([u32(200), u32(200), Buffer.from([8, 0, 0, 0, 0])])),
  chunk('IDAT', deflateSync(Buffer.concat(Array.from({ length: 200 }, () => Buffer.concat([Buffer.alloc(1), randomBytes(200)]))))),
  chunk('IEND', Buffer.alloc(0))]).toString('base64');
console.log(JSON.stringify({ mode, unit: { name: 'Top', subordinates: Array.from({ length: +n }, (_, i) => ({ name: 'U' + i, image: photo() })) } }));
```

## 5. Questions for the user

| No. | Question | What I would do | Answer, 2026-12-28 |
| --- | --- | --- | --- |
| 15 | Should the chart count three identical units as three, or as one symbol? | As three. | As three. Patch 15 is in. |
| D1 | Delete `improvement.md`? It is the brief for the look of the page, 1,116 lines. It was finished on 2026-12-19 and hasn't changed since. | Delete it. It stays in the history of the repository. | Deleted. |
| D2 | Delete the folder `unit-icons/`? The page uses the same 54 drawings from `src/imperial.rs`. Nothing reads the folder. | Delete it, unless you want to give the files to somebody. | Deleted. All 54 drawings are in `src/imperial.rs`, letter for letter. |
| D3 | Delete `family_tree.md`? It is the design of the Family tree tab, 708 lines. | Keep it. You asked for it, and it still changes with the tab. | Kept. |
| D4 | Split `src/symbol.rs`? It has 6,293 lines and does eight jobs, such as the key, the totals and the links. | Leave it. A split makes things easier to find, but it adds 92 lines, and every open branch has to be redone. If you want it, do it last and alone, as a pure move. | Left as it is. |
| D5 | Add a licence? The repository is public and has no `LICENSE` file, so nobody else may use the code. The 1,500 icons came in a zip without licence terms, and the README says "original artwork". | Decide who may use what. Name the maker of the icons in the README if it wasn't you. | No licence for now. The icons are the owner's, so "original artwork" stays. |
| D6 | Delete the 19 old branches on this computer? All of them are merged into `main`. | Delete only those that `git branch --merged main` lists, with `git branch -d`. The list also names `main`: never delete that one. Don't rely on `-d` alone: it also deletes a branch that was pushed but never merged. | Deleted. They were 20 by then. |
| D7 | Delete this file when all is done? | Yes, as with `FIX.md` and `PONYTAIL.md`, once the fixes are live and D1 to D6 are answered. It is in git since commit `d7978bd`, so it stays in the history. | Yes, with the last commit of `audit-open-items`. |

These commands did D1 and D2, once the patches were unpacked (section 2). They also took out the comments
and lines that pointed to those files.

```bash
git rm -q improvement.md && git apply --index target/audit/D1.patch && sed -i -E 's/ \(T[0-9]+\)//; s/, as 6\.4 has it:/:/' style.css src/symbol.rs && git commit -qa -F target/audit/D1.msg
git rm -rq unit-icons && git apply --index target/audit/D2.patch && git commit -q -F target/audit/D2.msg
```

Keep `imperial-forces-categories.md`: a test reads it.

## 6. Rules and traps

**Rules**

1. Never push, merge or open a pull request without the user's word. A push to `main` publishes the
   public site.
2. Finding 2 describes a weakness that was live until its fix was merged, on 2026-12-28.
3. Two agents never write to the same file at the same time.
4. If a patch proves wrong, say why, and make the smallest change that works. No new dependency,
   setting or layer.
5. Words that a user of the page reads: plain wording, standard military terms, and the names that
   the page has on its buttons.
6. Don't "fix" what section 7 lists.

**Traps**

- `trunk` fails on this computer unless `NO_COLOR=true` is set.
- `CARGO_PROFILE_TEST_OPT_LEVEL=1` makes the tests run in 11 seconds and not 45.
- Every copy of the repository needs a `target` folder of its own. Two copies that share one spoil
  each other's builds.
- `linking with link.exe failed: exit code: 1120` is a fault of the build, not of the code. It comes
  after a build that was stopped halfway, and now and then after a normal one. No test has run then.
  Delete `target/debug` and build again.
- On Windows, git keeps the files with one kind of line ending and the disk has another. `git apply`
  copes with it. A script that replaces several lines at once must accept both.
- `cargo test` can't run the code that talks to the browser (`impl Page` in `src/main.rs`). Findings
  1, 3, 4, 9, 10, 19, 20 and 22 to 26 show only in a real browser.
- The page draws a change after 120 ms and writes the address after 300 ms. Wait for both.
- Use a new browser profile for every build. With an old one I got the page from the cache, and a
  dead page passed the check.
- A test server that forbids caching (`no-store`) hides finding 1.
- In tests, `data:image/png;base64,AAAA` is no image after patch 2. Use
  `iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB`.
- Stop only the browsers and servers that you started, by their process number. The user's own
  browser is usually open.

## 7. Don't do these again

**Checked and right.** Reviewers wrote their own rules from the README and compared them with random
charts and trees.

- Strengths, equipment, stacks, collapsed units and overrides: 13,000 random charts on the Fantasy
  tab and as many on the 40K tab, in both views.
- The comparison on the Opposition tab: 5,000 random charts of each of the two.
- Attachments after moving, dropping and deleting: 27,000 random changes on each of the two tabs.
  Every one kept the right host.
- Layout of charts and labels: 4,500 random pictures of each of the two. Nothing overlaps.
- The key: 500 random charts of each of the two. Every entry stands on the chart.
- Lines, partners and children of a tree: 600 random trees.
- Hostile links and files: 4,500 random charts with damaged values. No crash, and no code got into
  the page. Fields that only the program sets have no effect in a file or in the library. In a link
  they have one, and it does no harm: on the Opposition tab, an individual can be made to count as a
  unit.
- The library: filled with 100 units and 40 drawings, exported, and imported into an empty browser,
  in Chrome and Firefox.
- 600 links from an older version. 597 pictures are the same, and three differ by a correction made
  since then.
- Undo and Redo: random walks of more than a hundred steps in both browsers, with reloads in
  between.
- Drag and drop, templates, PNG export of large charts, blocked storage, and two tabs at once.
- The page at 320 to 1440 px wide, with the keyboard, and its contrast in light and dark. No memory
  leak after 100 changes.
- Dead code and unused styles: none but finding 18.
- The deploy: its rights are narrow, and the tools that it downloads are checked by checksum (a
  fingerprint of the file). GitHub shows no warning on the last run.
- The 21 Rust packages: no known security problem in the OSV database on 2026-12-28.

**False alarms**

- "Work on two parts of `src/symbol.rs` always ends in a merge conflict." It doesn't. Git merges
  changes in different parts of one file.
- "Export PNG stays grey for good if the picture fails to load." No chart was found that does this.
- "An image goes to the wrong field if another file button is pressed while it loads." It does, but
  there is less than half a second to press it.
- "The picture that follows a drag has the same ids as the page." It has none.
- Lines 1319, 3011 and 3033 of `src/symbol.rs` look as if they did nothing. Without them, some
  pictures come out wrong.

**Known limits, left as they are**

- With full or blocked storage, the page warns that changes to the library will be lost. A unit or a
  drawing saved after that is gone when you leave the page and come back with Back. This is new since
  patch 1: before, it was still there until the page closed.
- A change made less than 300 ms before a reload is lost.
- The Export menu stays open after Escape. After Delete in the Library, the keyboard loses its
  place.
- If the browser fails to read a chosen file, for example because it was just deleted, nothing is
  said. I read this in the code and didn't see it happen.
- The Strength of an individual can be typed in but is never drawn.
- Labels of 240 letters in two fields of every unit are slow: 1 second a change at 60 units, 3
  seconds at 200.
- A slope traced from an image keeps small stairs. They are too small to see at the size it is
  drawn.
- The package `ttf-parser` gets no more fixes (RUSTSEC-2026-0192). Only `examples/outline_fonts.rs`
  uses it, on font files that you choose. The page doesn't contain it.

**Settled earlier, don't raise again:** testing pull requests before the merge; `opt-level`, `strip`
and `wasm-opt`; shorter icon paths; the licences of the three lettering fonts; the "?" on the
deployment chart, which marks a shared attachment only when it doesn't divide evenly; an icon that
is half hidden when a file made by hand gives a livery without a second colour; stored images are
never cleared; the links that the page makes leave images out.

---

**Verdict:** Healthy.

**Lean:** 17, 18 and 20 took out 28 lines, 19 took out 16 more, and D1 and D2 1,334 lines of old files. No dependency can go.

**Not checked:** a real phone, a real screen reader and Safari. Animated images within the limit, and
images with a large colour profile. The high-contrast themes of Windows: only Chrome's imitation of
them. The new deploy step on GitHub: only on this computer. A drag with the real mouse in Firefox:
there, a script sent the events. The artwork itself. `examples/outline_fonts.rs`, which needs the
fonts.

---

# Part B: the patches

All of them are commits now. Each heading is the message of its commit. The patches are in
order, and each one shows the file as it is after the ones before it. The six mends of section 2 are
not here: they are the last six commits of code in pull request 21.

### Patch 1: Library: a page that comes back with Back reads the saved units and drawings again

~~~diff
diff --git a/index.html b/index.html
--- a/index.html
+++ b/index.html
@@ -22,7 +22,7 @@
 <link data-trunk rel="rust" data-wasm-opt="0">
 <link data-trunk rel="inline" href="style.css">
 </head>
-<body onhashchange="location.reload()">
+<body onhashchange="location.reload()" onpageshow="if (event.persisted) dispatchEvent(new Event('storage'))">
 <!-- icon sprite: the buttons reference these icons with <use href="#i-…"> -->
 <link data-trunk rel="inline" type="html" href="icons.svg">
 <!-- the app bar and the toolbar are sticky together above 760 px -->
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -251,7 +251,8 @@ fn main() {
     });
     // the kept units are drawn as they would join the chart, in its look: once a setting is whole, not at every key of it
     on("look", "change", |page| page.shelve(false));
-    // another tab of this page has kept or forgotten a unit or a mark: this one takes it up, or would write over it
+    // another tab of this page has kept or forgotten a unit or a mark: this one takes it up, or would write over it. So may
+    // a page in this tab, while the browser kept this one for Back: `onpageshow` in index.html then sends the same event
     let win = PAGE.with(|page| page.win.clone());
     hear(&win, "storage", |page, event| {
         // none is named when all was cleared
~~~

### Patch 2: Images: one of more than 4 million pixels, or of unknown size, is refused

~~~diff
diff --git a/src/lineage.rs b/src/lineage.rs
--- a/src/lineage.rs
+++ b/src/lineage.rs
@@ -1148,7 +1148,7 @@ mod tests {
                 one("rank", RANKS.iter().copied().chain(["none such"]).collect(), 4),
                 one("status", STATUSES.iter().map(|s| s.0).chain(["none such"]).collect(), 4),
                 one("collapsed", vec!["1", "0"], 5),
-                one("image", vec!["data:image/png;base64,AAAA", "nothing drawn"], 2),
+                one("image", vec!["data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB", "nothing drawn"], 2),
                 one("imageonly", vec!["1"], 2),
                 one("fill", vec!["custom"], 4),
                 one("colour", vec!["#c9a227", "#123456", "red"], 2),
@@ -1252,14 +1252,14 @@ mod tests {
         }
         assert!((20..200).contains(&without), "{without} trees without a key");
         // a custom icon is drawn there as on the card, a drawing or an image, and is enough to call for a key
-        list("mode=tree", &[(0, "emblem=M0,0 L9,0 L9,9 Z&emblemname=Captain"), (0, "emblem=data:image/png;base64,AAAA")], |tree| {
+        list("mode=tree", &[(0, "emblem=M0,0 L9,0 L9,9 Z&emblemname=Captain"), (0, "emblem=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB")], |tree| {
             let items = legend(tree, style(tree[0].1));
             assert_eq!(items.iter().map(|i| (i.3.as_str(), i.1[2], i.1[3])).collect::<Vec<_>>()[1..], [("Captain", 48.0, 48.0), ("Custom icon", 72.0, 48.0)]);
-            assert!(items[2].0.starts_with("<image href=\"data:image/png;base64,AAAA\""));
+            assert!(items[2].0.starts_with("<image href=\"data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB\""));
         });
         // unticked, there is none, nor where images are all there is
         list("mode=tree", ALDO, |tree| assert_eq!(chart(tree).0.matches("<g transform").count(), ALDO.len()));
-        let image = "image=data:image/png;base64,AAAA&imageonly=1";
+        let image = "image=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB&imageonly=1";
         list("mode=tree&legend=1", &[(0, image), (1, image)], |tree| assert_eq!(chart(tree).0.matches("<g transform").count(), 2));
     }
 
@@ -1331,10 +1331,10 @@ mod tests {
         ("mode=tree-40k&style=krieg", &[(0, "name=Aldo&icon=command&fill=custom&colour=%236b6860"), (1, "group=Falk&fill=custom&colour=%236b6858"), (1, "group=Falk&icon=command"), (1, "fill=custom&colour=%236b6860")], &[
             "Falk: the icon is too faint on the custom colour (contrast 2.8:1, needs 3:1).", "Aldo: the icon is too faint on the custom colour (contrast 2.8:1, needs 3:1)."]),
         // what an image replaces cannot be seen, but the rest of the group can
-        ("mode=tree", &[(0, "group=Brand&fill=custom&colour=%23c9a227&image=data:image/png;base64,AAAA&imageonly=1"), (1, "group=Falk&fill=custom&colour=%23c9a227")], &[]),
-        ("mode=tree&style=ranger", &[(0, "fill=custom&colour=%23f0e080&image=data:image/png;base64,AAAA&imageonly=1")], &[]),
-        ("mode=tree-40k&style=krieg", &[(0, "group=Falk&fill=custom&colour=%236b6858"), (1, "group=Falk&icon=command&image=data:image/png;base64,AAAA&imageonly=1")], &[]),
-        ("mode=tree&style=ranger", &[(0, "group=Falk&fill=custom&colour=%23f0e080&image=data:image/png;base64,AAAA&imageonly=1"), (1, "group=Falk")], &["Falk: the custom colour is too faint on the background (contrast 1.1:1, needs 3:1)."]),
+        ("mode=tree", &[(0, "group=Brand&fill=custom&colour=%23c9a227&image=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB&imageonly=1"), (1, "group=Falk&fill=custom&colour=%23c9a227")], &[]),
+        ("mode=tree&style=ranger", &[(0, "fill=custom&colour=%23f0e080&image=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB&imageonly=1")], &[]),
+        ("mode=tree-40k&style=krieg", &[(0, "group=Falk&fill=custom&colour=%236b6858"), (1, "group=Falk&icon=command&image=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB&imageonly=1")], &[]),
+        ("mode=tree&style=ranger", &[(0, "group=Falk&fill=custom&colour=%23f0e080&image=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB&imageonly=1"), (1, "group=Falk")], &["Falk: the custom colour is too faint on the background (contrast 1.1:1, needs 3:1)."]),
         ("mode=tree&keynames=foster=Foster child, adopted=Ward", &[(0, "name=Aldo")], &["Names in the key: \"foster\" isn't a line or a mark."]),
     ];
 
diff --git a/src/symbol.rs b/src/symbol.rs
--- a/src/symbol.rs
+++ b/src/symbol.rs
@@ -395,6 +395,9 @@ pub fn worn(get: &dyn Fn(&str) -> String) -> Vec<String> {
 /// The most a picture a unit wears may take, in characters. The page shrinks every picture until it fits.
 pub const MAX_PICTURE: usize = 65_536;
 
+/// The most pixels a picture may have: the page's own have 160,000 at most.
+const MAX_PIXELS: f64 = 4e6;
+
 /// The fields a picture may stand in: a unit's own icon and badge and the chart's crest, each of which can hold a device
 /// as well, and the image over a unit or a person. No other field takes a picture, however a link or a file fills it.
 pub const DEVICES: &[&str] = &["emblem", "badge", "crestown", "image"];
@@ -406,28 +409,37 @@ pub fn picture(v: &str) -> Option<&str> {
     let body = ["data:image/png;base64,", "data:image/jpeg;base64,", "data:image/webp;base64,"].iter().find_map(|p| v.strip_prefix(p))?;
     let data = body.trim_end_matches('=');
     let base64 = !data.is_empty() && body.len() - data.len() <= 2 && data.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/');
-    (base64 && v.len() <= MAX_PICTURE).then_some(v)
+    // a few letters can unpack to a picture of a gigabyte, which would freeze the page
+    (base64 && v.len() <= MAX_PICTURE && pixels(v).is_some_and(|(w, h)| w * h <= MAX_PIXELS)).then_some(v)
 }
 
-/// The width and height of a picture that `picture` passes, in pixels, as the start of its file says.
-// shortcut: reads only the first 3 KB, so a JPEG with more than that before its size, as a camera writes, has none; read on if the page ever keeps a file as it was chosen.
+/// The width and height of a picture in pixels, as its file says, or none if it is no PNG, JPEG or WebP.
 fn pixels(picture: &str) -> Option<(f64, f64)> {
-    let file = bytes(&picture.split_once(',')?.1.chars().take(4096).map(|c| match c { '+' => '-', '/' => '_', c => c }).collect::<String>());
-    let two = |i: usize| Some([*file.get(i)?, *file.get(i + 1)?]);
+    let text = picture.split_once(',')?.1.as_bytes();
+    let six = |i: usize| BASE64.iter().position(|b| Some(b) == text.get(i).map(|c| match c { b'+' => &b'-', b'/' => &b'_', c => c }));
+    // four letters are three bytes. Only the bytes asked for are read, as a picture has some fifty thousand letters
+    let get = |i: usize| Some((six(i / 3 * 4 + i % 3)? << (2 + i % 3 * 2) | six(i / 3 * 4 + i % 3 + 1)? >> (4 - i % 3 * 2)) as u8);
+    let two = |i: usize| Some([get(i)?, get(i + 1)?]);
     let (big, little) = (|i| two(i).map(u16::from_be_bytes), |i| two(i).map(u16::from_le_bytes));
-    let (w, h) = match (file.first()?, file.get(15)?) {
-        // a PNG, a JPEG, in which the size stands in the first part that is a frame, and the three kinds of WebP
-        (0x89, _) => (big(18)?, big(22)?),
+    let (w, h) = match (get(0)?, get(15)?) {
+        // a PNG, a JPEG, in which the size stands in the first part that is a frame, and the three kinds of WebP.
+        // The first and the last kind have room for a size of more than two bytes, which is none here
+        (0x89, _) if (big(16)?, big(20)?) == (0, 0) => (big(18)?, big(22)?),
         (0xFF, _) => {
             let mut at = 2;
-            while !matches!(file.get(at + 1)?, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) {
-                at += 2 + usize::from(big(at + 2)?);
+            loop {
+                match (get(at)?, get(at + 1)?) {
+                    (0xFF, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) => break (big(at + 7)?, big(at + 5)?),
+                    (0xFF, 0xC4 | 0xC8 | 0xCC | 0xDA..=0xFE) => at += 2 + usize::from(big(at + 2)?),
+                    // a browser reads on past anything else, to a size that is not seen here
+                    _ => return None,
+                }
             }
-            (big(at + 7)?, big(at + 5)?)
         }
-        (_, b'X') => (little(24)?.saturating_add(1), little(27)?.saturating_add(1)),
-        (_, b'L') => ((little(21)? & 0x3FFF) + 1, (little(22)? >> 6 | little(23)? >> 8 << 10 & 0x3FFF) + 1),
-        _ => (little(26)? & 0x3FFF, little(28)? & 0x3FFF),
+        (b'R', b'X') if (get(26)?, get(29)?) == (0, 0) => (little(24)?.saturating_add(1), little(27)?.saturating_add(1)),
+        (b'R', b'L') => ((little(21)? & 0x3FFF) + 1, (little(22)? >> 6 | little(23)? >> 8 << 10 & 0x3FFF) + 1),
+        (b'R', b' ') => (little(26)? & 0x3FFF, little(28)? & 0x3FFF),
+        _ => return None,
     };
     (w > 0 && h > 0).then(|| (w.into(), h.into()))
 }
@@ -3887,6 +3899,28 @@ pub(crate) mod tests {
         }
     }
 
+    /// A few letters can hold a picture that fills the memory: by its size, under another kind's name, or with its size put
+    /// where only a browser finds it.
+    #[test]
+    fn large_pictures_are_refused() {
+        // PNGs of 2000 by 2000, 2000 by 2001 and 65537 by 1, a WebP of 16383 by 16383, a GIF, and JPEGs of 64 by 64, with 4 KB
+        // of comment ahead of that, and with a byte ahead of it that a browser skips
+        let jpeg = |ahead: &[u8]| {
+            let file = [&[0xFF, 0xD8], ahead, &[0xFF, 0xC0, 0, 11, 8, 0, 64, 0, 64, 1, 1, 0x11, 0, 0, 0, 0]].concat();
+            let text: String = file.chunks(3).flat_map(|c| { let n = c.iter().fold(0, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - c.len())); (0..=c.len()).map(move |i| BASE64[(n >> (18 - 6 * i) & 63) as usize] as char) }).collect();
+            format!("jpeg;base64,{}", text.replace('-', "+").replace('_', "/"))
+        };
+        let comment = [&[0xFF, 0xFE, 0x10, 0x02][..], &[0; 4096]].concat();
+        let files = [
+            ("png;base64,iVBORw0KGgoAAAANSUhEUgAAB9AAAAfQ".into(), true), ("png;base64,iVBORw0KGgoAAAANSUhEUgAAB9AAAAfR".into(), false), ("png;base64,iVBORw0KGgoAAAANSUhEUgABAAEAAAAB".into(), false),
+            ("webp;base64,UklGRh4AAABXRUJQVlA4TBEAAAAv/r//DwfQ//73v/+BiOh/AAA=".into(), false), ("png;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAAAAAAALAAAAAABAAEAAAICRAEAOw==".into(), false),
+            (jpeg(&[]), true), (jpeg(&comment), true), (jpeg(&[0xFF]), false), (jpeg(&[0]), false),
+        ];
+        for (file, drawn) in files {
+            assert_eq!(picture(&format!("data:image/{file}")).is_some(), drawn, "{file:.60}");
+        }
+    }
+
     #[test]
     fn hostile_input_stays_inert() {
         let svg = mark(&[
@@ -3988,7 +4022,7 @@ pub(crate) mod tests {
         assert_eq!(worn_by(&[&wells[..], &[("fill", "custom"), ("livery", "bend"), ("charge", "custom")]].concat()), ["#c9a227", "#123456", "#ffffff"]);
         assert!(worn_by(&[&[("livery", "\"><script>"), ("fill", "custom"), ("colour", bad)], &wells[..]].concat()).is_empty());
         // a picture is an image's data URL in base64, and nothing else passes for one
-        assert!(picture("data:image/png;base64,iVBORw0KGgo=").is_some() && picture("data:image/webp;base64,UklGRg").is_some());
+        assert!(picture("data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB").is_some());
         let long = format!("data:image/png;base64,{}", "A".repeat(MAX_PICTURE));
         for bad in ["data:image/svg+xml;base64,PHN2Zz4=", "data:image/png;base64,\"/><script>", "https://example.com/a.png", "data:image/png;base64,", "data:image/png;base64,QUJD===", "data:image/png,iVBOR", &long] {
             assert!(picture(bad).is_none(), "{bad:.60}");
@@ -5251,7 +5285,7 @@ pub(crate) mod tests {
         // a reference not found, not of 16 hex digits, or found to be no picture or another one, stays
         let refs = format!("emblem=picture%3A{hex}&badge=picture:{hex}&crestown=picture%3A{}&emblem=picture%3AZZ&badge=picture%3A{}", hex.to_uppercase(), "0".repeat(17));
         assert_eq!(unstow(&refs, &|_| None), refs);
-        for spoilt in ["<script>alert(1)</script>", "data:image/png;base64,AAAA\"><x", "data:image/png;base64,AAAA"] {
+        for spoilt in ["<script>alert(1)</script>", "data:image/png;base64,AAAA\"><x", "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB"] {
             assert_eq!(unstow(&refs, &|_| Some(spoilt.into())), refs, "{spoilt}");
         }
         // the unescaped spelling of a reference is found as well
@@ -5434,9 +5468,9 @@ pub(crate) mod tests {
                 assert!(vb[0] <= x - 4.0 + 0.01 && (vb[1] - y + 4.0).abs() < 0.02 && vb[0] + vb[2] >= x + w + 4.0 - 0.01, "{unit:?}: {vb:?}");
             }
         }
-        // a tall one is held to its height; one of no known size takes a square
+        // a tall one is held to its height, and a square one to its width
         assert_eq!(placed(&mark(&[("image", &format!("data:image/{}", files[0].0))]))[2..], [116.96, 200.0]);
-        assert_eq!(placed(&mark(&[("image", "data:image/png;base64,AAAA")]))[2..], [150.0, 150.0]);
+        assert_eq!(placed(&mark(&[("image", "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB")]))[2..], [150.0, 150.0]);
 
         // stacked, three alike are one symbol, but not with one that has an image
         let chart = |third: &str| {
~~~

### Patch 3: Links and files: a line break in a one-line field becomes a space

~~~diff
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -1000,7 +1000,9 @@ fn fill(form: &HtmlFormElement, fields: &str) {
         } else if let (Some(v), "radio") = (saved.get(&name), kind.as_str()) {
             // only ever switches a tile on, so a value no tile carries leaves the default standing
             Reflect::set(&form.elements().named_item(&name).unwrap(), &"value".into(), &v.into()).unwrap();
-        } else if let Some(v) = saved.get(&name).map(|v| v.replace("\r\n", "\n")) {
+        } else if let Some(v) = saved.get(&name).map(|v| v.replace("\r\n", "\n").replace('\r', "\n")) {
+            // a field of one line takes no line break, and what held one would be lost whole
+            let v = if kind == "text" { v.replace('\n', " ") } else { v };
             // a keyboard is held to a field's length, and a link or a file only here, where a stranger's
             // megabyte of notes would otherwise be kept fifty times over by Undo. Never shorter than any
             // label is drawn, so no chart draws otherwise; and a picture, in a field that may hold one, is
~~~

### Patch 4: Page: a message when the app doesn't start, or stops

~~~diff
diff --git a/index.html b/index.html
--- a/index.html
+++ b/index.html
@@ -19,6 +19,14 @@
 <link data-trunk rel="copy-file" href="og.png">
 <link data-trunk rel="copy-file" href="OFL-GrenzeGotisch.txt">
 <link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='15 40 170 120'%3E%3Cpath d='M39,50 L161,50 L175,64 L175,136 L161,150 L39,150 L25,136 L25,64 Z' fill='%23d2a94b' stroke='%231c1612' stroke-width='12'/%3E%3C/svg%3E">
+<!-- the program can't say so itself when it does not start, or stops -->
+<script>
+addEventListener('error', e => {
+  if ('ready' in document.body.dataset && !(e.error instanceof WebAssembly.RuntimeError)) return;
+  document.getElementById('message').textContent = "The app couldn't start, or it has stopped working. Reload the page to continue from your last saved change.";
+  document.getElementById('message').showPopover();
+}, true);
+</script>
 <link data-trunk rel="rust" data-wasm-opt="0">
 <link data-trunk rel="inline" href="style.css">
 </head>
diff --git a/src/presets.rs b/src/presets.rs
--- a/src/presets.rs
+++ b/src/presets.rs
@@ -424,6 +424,7 @@ mod tests {
 
     fn hooks(mode: &str) {
         let (html, lineage) = (page(mode), pack(mode).is_some());
+        assert!(!html.contains("data-ready"), "the deploy takes this mark, which only the code may set, as proof that the page started");
         let tags: Vec<&str> = html.split('<').filter_map(|t| t.split('>').next()).collect();
         let tag = |id: &str| {
             let found: Vec<&str> = tags.iter().copied().filter(|t| attr(t, "id") == Some(id)).collect();
~~~

### Patch 5: Deploy: the check opens every tab

~~~diff
diff --git a/.github/workflows/pages.yml b/.github/workflows/pages.yml
--- a/.github/workflows/pages.yml
+++ b/.github/workflows/pages.yml
@@ -38,8 +38,10 @@ jobs:
         run: |
           python3 -m http.server 8000 -d dist &
           sleep 1
-          google-chrome --headless=new --no-sandbox --virtual-time-budget=10000 --dump-dom http://localhost:8000/ > page.html
-          grep -q 'data-ready' page.html
+          for tab in "" 40k opposition tree tree-40k tree-free; do
+            google-chrome --headless=new --no-sandbox --virtual-time-budget=10000 --dump-dom "http://localhost:8000/#mode=$tab" > page.html
+            grep -q 'data-ready' page.html || { echo "The tab '$tab' does not start"; exit 1; }
+          done
       - uses: actions/upload-pages-artifact@v5
         with:
           path: dist
~~~

### Patch 6: Key: PERS is explained where it stands, and only there

~~~diff
diff --git a/src/symbol.rs b/src/symbol.rs
--- a/src/symbol.rs
+++ b/src/symbol.rs
@@ -2629,8 +2629,8 @@ fn legend(units: &[Unit], look: &Style) -> (Vec<Item>, Option<Item>) {
     };
     let sample = |i: usize, set: &[(&str, &str)]| cut(render(&|k: &str| set.iter().find(|s| s.0 == k).map_or_else(|| bare(i, k), |s| s.1.to_string())), 0.45);
     let find = |table: &'static [Art], id: String| table.iter().find(|a| a.id == id);
-    // the strength table says how many "PERS" the HQ of a formation holds, also of one that an image replaces
-    let staffed = (0..units.len()).any(|i| replaced[i] && leads(units, i) && count_of(&units[i].1("hqcount")).is_some());
+    // the strength table says how many "PERS" the HQ of a formation holds
+    let staffed = (0..units.len()).any(|i| leads(units, i) && count_of(&units[i].1("hqcount")).is_some());
     let gets: Vec<_> = units.iter().zip(&replaced).map(|(u, &replaced)| visible(u.1, replaced)).collect();
     let units = &units.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect::<Vec<Unit>>()[..];
 
@@ -2739,7 +2739,8 @@ fn legend(units: &[Unit], look: &Style) -> (Vec<Item>, Option<Item>) {
     if let Some((i, p)) = (0..units.len()).find(|&i| embedded(units, i)).and_then(|i| Some((i, over(units, i)?))) {
         put(("", ""), cut(carry(&|k: &str| bare(p, k), &[&|k: &str| bare(i, k)]).0, 0.45), RELATIONS[EMBEDDED - 1].1);
     }
-    if staffed || units.iter().any(|u| strength(&u.1("count")).ends_with(PERS)) {
+    // a strength is drawn where labels are, and never beside an individual
+    if staffed || (0..units.len()).any(|i| units[i].1("labels") == "1" && !embedded(units, i) && strength(&units[i].1("count")).ends_with(PERS)) {
         put(("", ""), (String::new(), [0.0; 4], 1.0), MARKS[5]);
     }
     // Label positions: the bare frame of the first symbol, with the name of each field the chart shows written where that field
@@ -6324,4 +6325,14 @@ pub(crate) mod tests {
         show("Units alike that wear different marks; one with its own device is a type of its own", "mode=40k&style=app6", &alike);
         std::fs::write("target/own-key.html", html).unwrap();
     }
+
+    /// The key explains "PERS" where the chart or the strength table says it, and only there.
+    #[test]
+    fn the_key_explains_pers_where_it_stands() {
+        let said = |tree: &[(usize, &str)]| keyed("", tree).0.into_iter().any(|i| i.3 == MARKS[5]);
+        assert!(said(&[(0, "labels=1&count=4 tanks&hqcount=12"), (1, "icon=foot")]), "in the table, as the HQ element");
+        assert!(said(&[(0, "labels=1&count=100")]) && !said(&[(0, "labels=1&count=4 tanks&hqcount=12")]));
+        assert!(!said(&[(0, "count=100")]), "without labels no strength is drawn");
+        assert!(!said(&[(0, "labels=1"), (1, "labels=1&relation=embedded&count=1")]), "nor beside an individual");
+    }
 }
~~~

### Patch 7: Names in the key, Echelon names: room for all of them

~~~diff
diff --git a/index.html b/index.html
--- a/index.html
+++ b/index.html
@@ -121,7 +121,7 @@ addEventListener('error', e => {
             <label>Display <select name="display"><option value="">All labels</option></select></label>
             <label>Classification marking <input type="text" name="marking" maxlength="48" placeholder="e.g. For the High Thane's eyes" data-g="e.g. Vermillion level, or SECRET"></label>
             <label>Motto <input type="text" name="footer" maxlength="48" placeholder="e.g. Stone remembers" data-g="e.g. Only in death does duty end"></label>
-            <label>Echelon names <input type="text" name="sizenames" maxlength="120" placeholder="e.g. company=Clan" data-g="e.g. regiment=Chapter"></label>
+            <label>Echelon names <input type="text" name="sizenames" maxlength="750" placeholder="e.g. company=Clan" data-g="e.g. regiment=Chapter"></label>
             <div class="checks"><label><input type="checkbox" name="legend" value="1" checked> Show key</label><label><input type="checkbox" name="wrap" value="1"> Wrap long labels</label></div>
           </div>
         </details>
@@ -582,7 +582,7 @@ addEventListener('error', e => {
             <label>Crest <select name="crest"><option value="">Default</option></select></label>
             <label class="crestown">Custom crest <input type="text" name="crestown" maxlength="1200" placeholder="e.g. M0,0 L40,0 L20,40 Z"></label>
             <label>Motto <input type="text" name="footer" id="word-footer" maxlength="48" placeholder="e.g. Stone remembers"></label>
-            <label>Names in the key <input type="text" name="keynames" id="word-keynames" maxlength="120" placeholder="e.g. adopted=Foster child" aria-describedby="hint-keynames"> <small class="hint" id="hint-keynames" aria-hidden="true">Help lists the names you can change.</small></label>
+            <label>Names in the key <input type="text" name="keynames" id="word-keynames" maxlength="600" placeholder="e.g. adopted=Foster child" aria-describedby="hint-keynames"> <small class="hint" id="hint-keynames" aria-hidden="true">Help lists the names you can change.</small></label>
             <div class="checks"><label><input type="checkbox" name="legend" value="1" checked> Show key</label></div>
           </div>
         </details>
~~~

### Patch 8: Help and README: the exported library has no drawings

~~~diff
diff --git a/README.md b/README.md
--- a/README.md
+++ b/README.md
@@ -421,7 +421,8 @@ The Customise section of the form changes the selected unit only.
 - Save to library stores a unit and its subordinates in the browser, as a tile that can be added
   under any unit. Save to library on the drawing pad stores a drawing or an image. The library holds
   100 units, or fewer if they have images, Fantasy and Warhammer 40,000 together.
-- Export library and Import library… move the saved units to another browser.
+- Export library and Import library… move the saved units to another browser. Saved drawings, 40 at
+  most, aren't included.
 - Undo and Redo, or Ctrl+Z and Ctrl+Y outside a text field, step through the last 50 changes.
 
 ## Examples
diff --git a/index.html b/index.html
--- a/index.html
+++ b/index.html
@@ -266,7 +266,7 @@ addEventListener('error', e => {
     <li>Copy style and Paste style copy colours, outline, hatching, lettering and badge to another unit.</li>
     <li>Apply to subordinates applies the selected unit's style to all its subordinates.</li>
     <li>Save to library stores a unit and its subordinates in this browser, to add to any chart. The library holds 100 units, or fewer if they have images, Fantasy and Warhammer 40,000 together.</li>
-    <li>Export library and Import library… move your library to another browser.</li>
+    <li>Export library and Import library… move your saved units to another browser. Saved drawings aren't included.</li>
   </ul>
   <h3>Save, share and export</h3>
   <ul>
~~~

### Patch 9: Family trees: typing no longer reads the images of the other persons

~~~diff
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -1294,7 +1294,12 @@ impl Page {
         let get = |k: &str| data.get(k).as_string().or_else(|| look.get(k).as_string()).unwrap_or_default();
         let (svg, name, words) = match self.tree {
             // a person's colour is that of their group, which the tree has to say
-            Some(_) => (read_in(&self.units.borrow(), &self.settings(), |list| lineage::card(list, self.at.get())), lineage::called(&get), lineage::called(&get)),
+            Some(_) => {
+                // of the others only the groups and the colours count, and their images take long to read
+                let at = self.at.get();
+                let units: Vec<_> = self.units.borrow().iter().enumerate().map(|(i, u)| (u.0, if i == at { u.1.clone() } else { without(&u.1, symbol::DEVICES) })).collect();
+                (read_in(&units, &self.settings(), |list| lineage::card(list, at)), lineage::called(&get), lineage::called(&get))
+            }
             None => (symbol::render(&get), called(&get), symbol::describe(&get)),
         };
         let preview = self.doc.get_element_by_id("preview").unwrap();
~~~

### Patch 10: Page: the unit types are hidden before the first layout

~~~diff
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -172,6 +172,8 @@ fn main() {
         let head = page.units.borrow()[0].1.clone();
         fill(&page.look, if head.split('&').all(|f| f.is_empty() || f.starts_with("mode=")) { "" } else { &head });
         page.behead(&mut page.units.borrow_mut());
+        // reading the form lays the page out, which takes long while the tiles of every category show
+        page.sift();
         let units = page.units.borrow().len();
         page.pass(0..units);
         page.fit(true);
~~~

### Patch 11: Links: only a % starts a code

~~~diff
diff --git a/src/symbol.rs b/src/symbol.rs
--- a/src/symbol.rs
+++ b/src/symbol.rs
@@ -3348,12 +3348,15 @@ fn unescape(v: &str) -> String {
     let (b, mut out, mut i) = (v.as_bytes(), vec![], 0);
     while let Some(&c) = b.get(i) {
         let hex = |j: usize| b.get(j).and_then(|h| (*h as char).to_digit(16));
-        match (c, hex(i + 1), hex(i + 2)) {
-            (b'+', ..) => out.push(b' '),
-            (b'%', Some(h), Some(l)) => {
-                out.push((h * 16 + l) as u8);
-                i += 2;
-            }
+        match c {
+            b'+' => out.push(b' '),
+            b'%' => match (hex(i + 1), hex(i + 2)) {
+                (Some(h), Some(l)) => {
+                    out.push((h * 16 + l) as u8);
+                    i += 2;
+                }
+                _ => out.push(c),
+            },
             _ => out.push(c),
         }
         i += 1;
~~~

### Patch 12: Tests: a colour or a name can't end its attribute

~~~diff
diff --git a/src/symbol.rs b/src/symbol.rs
--- a/src/symbol.rs
+++ b/src/symbol.rs
@@ -4033,6 +4033,13 @@ pub(crate) mod tests {
         }
     }
 
+    /// What a link puts in a colour or a name can't end the attribute it is written in, however short it is.
+    #[test]
+    fn attributes_can_not_be_ended() {
+        assert_eq!(["#12aBcF", "#\"><b>", "#12345", "#12345g", "#1234567", "1234567"].map(hex), [Some("#12aBcF"), None, None, None, None, None]);
+        assert_eq!(esc("a\"b<c>d&e\u{1}\u{fffe}"), "a&quot;b&lt;c&gt;d&amp;e");
+    }
+
     /// A chart of 15 units over 3 levels, in looks that stretch their marks every way. No mark comes
     /// nearer another than the chart's own spacing, every unit hangs below the one it is under, which
     /// stands midway over its own, and the lines between them turn in clear ground.
~~~

### Patch 13: Tests: seven rules of the key, the totals, the stacks and the columns

~~~diff
diff --git a/src/symbol.rs b/src/symbol.rs
--- a/src/symbol.rs
+++ b/src/symbol.rs
@@ -6270,6 +6270,25 @@ pub(crate) mod tests {
         assert_eq!(keyed("", &[(0, "icon=foot&fill=custom&colour=#2a3f7e&labels=1&name=A"), (1, "icon=foot&fill=custom&colour=#2a3f7e")]).1.len(), 2);
     }
 
+    /// Affiliations, relations and movement in the key, estimates and missing equipment in the checks, and foes in a stack.
+    #[test]
+    fn small_rules_hold() {
+        let words = |look: &str, tree: &[(usize, &str)]| keyed(look, tree).0.into_iter().map(|i| i.3).collect::<Vec<_>>();
+        let mixed = words("", &[(0, "folk=dwarf"), (1, "folk=dwarf&standing=foe&relation=detached"), (1, "folk=dwarf&direction=90")]);
+        assert_eq!(mixed, ["Dwarf, friendly", "Dwarf, hostile", MARKS[4], ORGANIC, "Detached"]);
+        assert!(!words("display=org", &[(0, "folk=dwarf&direction=90")]).contains(&MARKS[4].to_string()));
+        let odd = |top: &str, sub: &str| keyed("", &[(0, top), (1, sub)]).1;
+        assert!(odd("name=A&count=120", "count=100?").is_empty());
+        assert_eq!(odd("name=A&wargear=4 Cannon", "wargear=2 Axes"), ["A: equipment lists 4 Cannon, but the HQ element and subordinate units total 0."]);
+        // in black and white a foe's symbol looks like a friend's, and the two are still no stack
+        let symbols = |two: &str| list("style=mono&stacksubs=1", &[(0, ""), (1, "count=100"), (1, two)], |units| arrange(units, |list, _| list.len()));
+        assert_eq!((symbols("count=100"), symbols("count=100&standing=foe")), (2, 3));
+        // the line down a column runs left of every symbol, and barbed wire reaches 6 either side of it
+        let svg = list("flow=vertical", &[(0, ""), (1, ""), (1, "")], |units| chart(units).0);
+        let west = paths(svg.split("<g transform").next().unwrap()).iter().flat_map(|p| &p.1).flat_map(|s| &s.0).fold(f64::MAX, |m, p| m.min(p.0));
+        assert!(viewbox(&svg)[0] <= west - 6.0, "a column's line is cut off");
+    }
+
     /// `cargo test gallery -- --ignored` also writes target/own-key.html: a chart of each mode that uses everything a
     /// unit can make its own, with its key, and charts that trip each new check, their lines listed under them.
     #[test]
~~~

### Patch 14: Tests: the picture of a tree says what its fields say

~~~diff
diff --git a/src/lineage.rs b/src/lineage.rs
--- a/src/lineage.rs
+++ b/src/lineage.rs
@@ -858,7 +858,7 @@ mod tests {
                     });
                     check(&svg);
                     assert!(size.iter().all(|s| s.is_finite() && *s > 100.0));
-                    seen.insert(svg);
+                    seen.insert(svg.split_once("</title>").unwrap().1.to_string());
                 }
                 if ["folk", "icon", "status", "rank"].contains(&name) {
                     assert_eq!(seen.len(), items.len(), "{}: two options of {name} look the same", pack.mode);
@@ -972,6 +972,7 @@ mod tests {
             let b = boxes[i];
             assert!(drawn.iter().flatten().all(|p| p.0 > b[0] && p.0 < b[2] && p.1 > b[1] && p.1 < b[3]), "person {i} is drawn outside the box");
             // an image stands over all else of the person
+            assert_eq!(card.contains("<image "), picture(&tree[i].1("image")).is_some(), "the image of person {i}");
             if card.contains("<image ") {
                 let [left, top, wide, high] = placed(card);
                 assert!(x + left > b[0] && y + top > b[1] && x + left + wide < b[2] && drawn.iter().flatten().all(|p| p.1 > y + top + high), "the image of person {i} is out of place");
@@ -1176,6 +1177,50 @@ mod tests {
         list(look, &tree.iter().zip(&own).map(|(p, own)| (p.0, own.as_str())).collect::<Vec<_>>(), with)
     }
 
+    /// The pictures of a key are those of what it names, no two alike, and a custom icon is on the card and not in the key alone.
+    /// Children of the same parents who are joined in different ways each have a line of their pattern, below a plain one that
+    /// they share, and the lines to several partners are numbered from the first on the list, above the line.
+    #[test]
+    fn the_picture_says_what_the_fields_say() {
+        for pack in PACKS {
+            let mut all: Vec<String> = pack.frames.iter().map(|f| format!("folk={}", f.0)).chain(pack.icons.iter().map(|i| format!("icon={}", i.0))).collect();
+            all.extend(RANKS.iter().map(|r| format!("rank={r}")).chain(STATUSES.iter().map(|s| format!("status={}", s.0))));
+            // a consort has the dashed line of an adopted child
+            all.extend(TIES[..6].iter().map(|t| format!("tie={}", t.0)).chain(["emblem=M0,0 L9,0 L9,9 Z".into()]));
+            let tree: Vec<(usize, &str)> = all.iter().enumerate().map(|(i, p)| (usize::from(i > 0), p.as_str())).collect();
+            list(&format!("mode={}", pack.mode), &tree, |tree| {
+                let items = legend(tree, style(tree[0].1));
+                assert_eq!(items.len(), pack.frames.len() + pack.icons.len() + 3 + 3 + 6 + 1);
+                assert_eq!(items.iter().map(|i| &i.0).collect::<HashSet<_>>().len(), items.len(), "{}: two pictures of the key are alike", pack.mode);
+            });
+        }
+        let one = |fields: &str| list("mode=tree", &[(0, fields)], |tree| card(tree, 0));
+        assert!(one("emblem=M0,0 L9,0 L9,9 Z").matches("<path").count() > one("").matches("<path").count());
+        assert!(viewbox(&one("rank=head"))[1] < viewbox(&one(""))[1] - 30.0, "a mark stands on the frame");
+        for flow in ["", "vertical"] {
+            let wires = list(&format!("mode=tree&flow={flow}"), &[(0, ""), (1, "tie=adopted"), (1, "tie=natural"), (1, "tie=sworn")], |tree| chart(tree).0);
+            let look = &kit("").looks[0];
+            for pattern in ["solid", "dashed", "dotted", "chain"] {
+                assert!(wires.contains(&wire("", look.line, pattern, look.paper)["<path d=\"".len()..]), "{flow}: no {pattern} line");
+            }
+        }
+        let (svg, _, boxes) = list("mode=tree", &[(0, ""), (1, "tie=spouse"), (1, "tie=spouse")], chart);
+        let (left, line) = (viewbox(&svg)[0] + boxes[0][0], TIE - 5.0);
+        let numbers: Vec<(bool, usize)> = paths(&svg).into_iter().filter(|p| !p.0.contains("stroke")).map(|p| {
+            let points: Vec<(f64, f64)> = p.1.into_iter().flat_map(|s| s.0).collect();
+            assert!(points.iter().all(|p| p.1 < line), "a number stands on the line");
+            (points[0].0 > left, points.len())
+        }).collect();
+        let digit = |t: &str| {
+            let mut c = Canvas { out: String::new(), bb: [0.0; 4], ink: "#000", hand: hand(&|k: &str| if k == "mode" { "tree".into() } else { String::new() }, false), dry: false };
+            c.text(t, 0.0, 0.0, 14.0, 0.0);
+            c.out.matches(',').count()
+        };
+        assert!(digit("1") != digit("2") && numbers.contains(&(true, digit("1"))) && numbers.contains(&(false, digit("2"))), "{numbers:?}");
+        let wide = |fields: &str| list("mode=tree", &[(0, fields)], |tree| chart(tree).0.split(" width=\"").nth(1).unwrap().split('"').next().unwrap().parse::<f64>().unwrap());
+        assert!((wide("scale=200") / wide("scale=100") - 2.0).abs() < 0.02, "the export size of the first person");
+    }
+
     /// The key names all that the tree shows and nothing else, each once and in order, by the names that the user gave; what
     /// is hidden is not in it, and it stands clear of the tree.
     #[test]
~~~

### Patch 15: Charts: titles, labels and collapsed units count identical units

~~~diff
diff --git a/src/symbol.rs b/src/symbol.rs
--- a/src/symbol.rs
+++ b/src/symbol.rs
@@ -1538,7 +1538,8 @@ pub fn describe_chart(units: &[Unit]) -> String {
         view if view == VIEWS[1].0 => "order of battle and deployment",
         _ => "order of battle",
     };
-    let n: usize = (0..units.len()).filter(|&i| !embedded(units, i)).map(|i| units[i].1("units").parse().unwrap_or(1)).sum();
+    let many = many(units);
+    let n = (0..units.len()).filter(|&i| !embedded(units, i)).map(|i| units[i].1("many").parse().unwrap_or(many[i])).fold(0, u64::saturating_add);
     format!("{name}: {view}, {n} {}", if n == 1 { "unit" } else { "units" })
 }
 
@@ -1865,6 +1866,10 @@ fn fold<T>(units: &[Unit], places: &[usize], with: impl FnOnce(&[Unit], &[Vec<us
         return with(units, &places.iter().map(|&p| vec![p]).collect::<Vec<_>>());
     }
     let open = |i: usize| under(units, i).filter(move |&j| !shut[i] || embedded(units, j));
+    // the units left out under one, and how many units those and it are in all
+    let hidden = |i: usize| (i + 1..branch(units, i)).filter(move |&j| shut[i] && (units[j].0 > units[i].0 + 1 || !embedded(units, j)));
+    let told = |i: usize, k: &str| units[i].1(k).parse::<u64>().unwrap_or(1);
+    let number = |i: usize| hidden(i).filter(|&j| !embedded(units, j)).fold(told(i, "many"), |n, j| n.saturating_add(told(j, "many")));
     let tallies = tallies(units);
     let shown: Vec<(String, &str)> = (0..units.len()).map(|i| shown(units, &tallies, i)).collect();
     // identical units have one number: drawn alike but for what may differ, with identical units under them
@@ -1898,7 +1903,7 @@ fn fold<T>(units: &[Unit], places: &[usize], with: impl FnOnce(&[Unit], &[Vec<us
             }
         }
         todo.extend(next.into_iter().rev());
-        let left: Vec<usize> = group.iter().filter(|&&i| shut[i]).flat_map(|&i| (i + 1..branch(units, i)).filter(move |j| open(i).all(|k| k != *j))).collect();
+        let left: Vec<usize> = group.iter().flat_map(|&i| hidden(i)).collect();
         drawn.push((group, left));
     }
     let stand = |(group, left): &(Vec<usize>, Vec<usize>)| {
@@ -1907,27 +1912,32 @@ fn fold<T>(units: &[Unit], places: &[usize], with: impl FnOnce(&[Unit], &[Vec<us
             return vec![];
         }
         let sum = |of: &dyn Fn(usize) -> Tally| group.iter().fold(Tally::default(), |t, &i| t.and(&of(i)));
+        let add = |of: &dyn Fn(usize) -> u64| group.iter().fold(0u64, |n, &i| n.saturating_add(of(i)));
+        // as the strength, for one of the identical units above it
+        let share = |of: &dyn Fn(usize) -> u64| add(&|i| of(i).div_ceil(told(i, "above")));
+        let identical = share(&|i| told(i, "many"));
         let (all, hq) = (sum(&|i| tallies[i].clone()), sum(&|i| holds(units, i)));
         let [total, totalkit] = all.told();
         let each: Vec<String> = group.iter().map(|&i| strength(shown[i].0.trim())).collect();
         let count = match all.pers() {
             _ if n == 1 => shown[i].0.clone(),
-            _ if !each[0].is_empty() && each.iter().all(|t| *t == each[0]) => format!("{n} \u{d7} {}", each[0]),
-            t if t.is_empty() => format!("{n} units"),
-            t => format!("{n} units, {t} {PERS}"),
+            t if !each[0].is_empty() && (identical == n as u64 || t.is_empty()) && each.iter().all(|t| *t == each[0]) => format!("{n} \u{d7} {}", each[0]),
+            t if t.is_empty() => format!("{identical} units"),
+            t => format!("{identical} units, {t} {PERS}"),
         };
         let mut told = vec![
             ("name", together(&group.iter().map(|&i| units[i].1("name")).collect::<Vec<_>>())),
             ("count", count),
             ("adjust", shown[i].1.into()),
-            ("stack", (n as u64 * copies(units[i].1)).min(4).to_string()),
+            ("stack", identical.min(4).to_string()),
             ("total", total),
             ("totalkit", totalkit),
             ("hqcount", if hq.pers == 0 { String::new() } else { hq.pers() }),
             ("hqkit", hq.told()[1].clone()),
             ("leads", if leads(units, i) { "1" } else { "" }.into()),
             ("alike", n.to_string()),
-            ("units", (n + left.iter().filter(|&&j| !embedded(units, j)).count()).to_string()),
+            ("units", share(&number).to_string()),
+            ("many", add(&number).to_string()),
         ];
         let says = |i: usize, k: &str| units[i].1(k).trim().to_lowercase();
         told.extend(VARIES.iter().filter(|k| group.iter().any(|&j| says(j, k) != says(i, k))).map(|k| (*k, String::new())));
@@ -2089,7 +2099,7 @@ fn deploy<T>(units: &[Unit], with: impl FnOnce(&[Unit], &[usize]) -> T) -> T {
         held[n] = all;
         // the HQ element of a unit that has none under it but those attached to it is what it holds itself
         let hq = |held: &str, own: &str| if !get(own).trim().is_empty() && leads(&list, n) && !leads(units, i) { get(own) } else { get(held) };
-        told[n] = vec![("count", count), ("wargear", wargear), ("hqcount", hq("hqcount", "count")), ("hqkit", hq("hqkit", "wargear")), ("total", sum), ("totalkit", sumkit)];
+        told[n] = vec![("count", count), ("wargear", wargear), ("hqcount", hq("hqcount", "count")), ("hqkit", hq("hqkit", "wargear")), ("total", sum), ("totalkit", sumkit), ("many", many[i].to_string()), ("above", each.to_string())];
         if drawn > 1 {
             told[n].push(("stack", drawn.min(4).to_string()));
         }
@@ -4078,7 +4088,7 @@ pub(crate) mod tests {
         assert!(svg.starts_with("<svg ") && svg.ends_with("</g></svg>"), "{head}");
         assert_eq!((vb[2], vb[3], boxes.len()), (round(size[0]), round(size[1]), n));
         assert!(head.contains(&format!(" width=\"{}\" height=\"{}\" ", (size[0] / 2.0).round(), (size[1] / 2.0).round())), "{head}");
-        assert!(head.ends_with("<title>Dwarf, Lord / General, XX Army / Throng, Throng of the Eastern Gate: order of battle, 15 units</title>"), "{head}");
+        assert!(head.ends_with("<title>Dwarf, Lord / General, XX Army / Throng, Throng of the Eastern Gate: order of battle, 26 units</title>"), "{head}");
         let spots = stand_clear(&units, &svg, &boxes);
         assert_eq!(spots.len(), n);
         for (i, unit) in units.iter().enumerate() {
@@ -5757,7 +5767,7 @@ pub(crate) mod tests {
                     let (t, mut all) = (tallies(list), places.concat());
                     all.sort_unstable();
                     assert!(all.into_iter().eq(0..tree.len()), "each unit is stood for once: {places:?}");
-                    let n = (0..units.len()).filter(|&i| !embedded(units, i)).count();
+                    let n: u64 = many(units).iter().enumerate().filter(|u| !embedded(units, u.0)).map(|u| u.1).sum();
                     assert!(describe_chart(list).ends_with(&format!(" {n} {}", if n == 1 { "unit" } else { "units" })), "{n}: {}", describe_chart(list));
                     let rows: Vec<String> = (0..list.len()).map(|i| format!("{} {}: {} [{}] {}", list[i].0, list[i].1("name"), shown(list, &t, i).0, list[i].1("stack"), places[i].len())).collect();
                     (rows, format!("{}, {}", t[0].pers(), listed(&t[0].kit, MAX_KINDS)))
@@ -5875,6 +5885,22 @@ pub(crate) mod tests {
         }
     }
 
+    /// The title of a chart counts identical units as the comparison does, drawn, stacked or hidden.
+    #[test]
+    fn the_title_counts_identical_units() {
+        for look in ["", "&collapsed=1", "&stacksubs=1"] {
+            let tree = [(0, format!("name=A{look}")), (1, "name=B&stack=3".into()), (1, "name=C".into())];
+            assert_eq!(list("", &tree, |units| arrange(units, |list, _| describe_chart(list))), "A: order of battle, 5 units", "{look}");
+        }
+        // so does a symbol that stands for several, but under a stacked unit it has, as its strength, those of one. A link can't set the numbers that this is worked out from
+        let says = |look: &str, tree: &[(usize, &str)]| list(look, tree, |units| arrange(units, |list, _| [list[1].1("count"), list[1].1("units"), describe_chart(list)]));
+        assert_eq!(says("", &[(0, "name=A&stacksubs=1"), (1, "stack=2&count=20"), (1, "stack=2&count=20")]), ["4 units, 80 PERS", "4", "A: order of battle, 5 units"]);
+        assert_eq!(says("", &[(0, "name=A&stack=2"), (1, "collapsed=1&many=0&above=0"), (2, "stack=3&count=5&many=7")]), ["15", "4", "A: order of battle, 10 units"]);
+        // six of each, though no more than four frames are drawn
+        let lent = [(0, "name=A&stacksubs=1"), (0, "name=B&stack=3"), (1, "stack=2&count=10&attachedto=A"), (1, "stack=2&count=20&attachedto=A")];
+        assert_eq!(says("view=deployment", &lent), ["12 units, 180 PERS", "12", "A and 1 more: deployment, 16 units"]);
+    }
+
     /// The designations of identical units read as one: what they share once, and what follows on as a range.
     #[test]
     fn designations_read_as_one() {
~~~

### Patch 16: Family trees: an issue for a person in no group with the colour of one

~~~diff
diff --git a/index.html b/index.html
--- a/index.html
+++ b/index.html
@@ -353,7 +353,7 @@ addEventListener('error', e => {
   <h3>Issues</h3>
   <ul>
     <li>Issues are listed under the tree. A partner can't be at the top of the tree or under another partner, so such a person is drawn as a top person or as a child.</li>
-    <li>Groups are listed if two of them have the same colour, or if one has several custom colours.</li>
+    <li>Groups are listed if two of them have the same colour, or if one has several custom colours. A person without a group is listed if their custom colour is that of a group.</li>
     <li>A custom colour is listed if the icon is hard to see on it. In themes that draw outlines only, it is listed if it is hard to see on the background.</li>
     <li>Entries in Names in the key are listed if they aren't a line or a mark.</li>
   </ul>
diff --git a/src/lineage.rs b/src/lineage.rs
--- a/src/lineage.rs
+++ b/src/lineage.rs
@@ -662,7 +662,12 @@ pub fn checks(units: &[Unit]) -> Vec<String> {
         out.push(format!("{} have the same colour.", listed(names, "groups")));
     }
     // a custom colour is judged once for a group, and for each person in none
-    let alone = (0..units.len()).filter(|&i| named(units[i].1, "group").is_none()).filter_map(|i| Some((called(units[i].1), custom(units[i].1)?, vec![i]))).filter(|p| instead(units[p.2[0]].1).is_none());
+    let alone: Vec<(String, String, Vec<usize>)> = (0..units.len()).filter(|&i| named(units[i].1, "group").is_none()).filter_map(|i| Some((called(units[i].1), custom(units[i].1)?, vec![i]))).filter(|p| instead(units[p.2[0]].1).is_none()).collect();
+    for (who, colour, _) in &alone {
+        if let Some(g) = groups.iter().find(|g| g.colour == *colour) {
+            out.push(format!("{who}: this person is in no group, but has the colour of {}.", g.name));
+        }
+    }
     for (who, colour, persons) in groups.into_iter().filter(|g| !g.own.is_empty()).map(|g| (g.name, g.colour, g.who)).chain(alone) {
         let icon = |&i: &usize| {
             let (get, emblem) = (units[i].1, units[i].1("emblem"));
@@ -1372,7 +1377,7 @@ mod tests {
         ("mode=tree", &[(0, "name=Aldo&group=Brand&fill=custom&colour=%23c9a227"), (1, "group=Falk&fill=custom&colour=%23c9a227")], &["Brand and Falk have the same colour."]),
         ("mode=tree&style=mono", &[(0, "group=Brand"), (1, "group=Falk"), (1, "group=Lenz")], &["Brand and Lenz have the same colour."]),
         ("mode=tree&style=ranger", &[(0, "name=Aldo&fill=custom&colour=%23f0e080"), (1, "group=Falk&fill=custom&colour=%23f0e080"), (1, "group=Falk")], &[
-            "Falk: the custom colour is too faint on the background (contrast 1.1:1, needs 3:1).", "Aldo: the custom colour is too faint on the background (contrast 1.1:1, needs 3:1)."]),
+            "Aldo: this person is in no group, but has the colour of Falk.", "Falk: the custom colour is too faint on the background (contrast 1.1:1, needs 3:1).", "Aldo: the custom colour is too faint on the background (contrast 1.1:1, needs 3:1)."]),
         ("mode=tree-40k&style=krieg", &[(0, "name=Aldo&icon=command&fill=custom&colour=%236b6860"), (1, "group=Falk&fill=custom&colour=%236b6858"), (1, "group=Falk&icon=command"), (1, "fill=custom&colour=%236b6860")], &[
             "Falk: the icon is too faint on the custom colour (contrast 2.8:1, needs 3:1).", "Aldo: the icon is too faint on the custom colour (contrast 2.8:1, needs 3:1)."]),
         // what an image replaces cannot be seen, but the rest of the group can
~~~

### Patch 17: Key: one search for its place, for charts and trees

~~~diff
diff --git a/src/lineage.rs b/src/lineage.rs
--- a/src/lineage.rs
+++ b/src/lineage.rs
@@ -604,23 +604,14 @@ pub fn chart(units: &[Unit]) -> (String, [f64; 2], Vec<[f64; 4]>) {
     let [mut x0, y0, mut x1, mut y1] = taken.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |m, b| [m[0].min(b[0]), m[1].min(b[1]), m[2].max(b[0] + b[2]), m[3].max(b[1] + b[3])]);
     let items = if top("legend") == "1" { legend(units, look) } else { vec![] };
     if !items.is_empty() {
-        // as wide and where it leaves the tree least tall, and of two as tall the narrower, as the key of a unit chart
         let key = |wide: f64, dry: bool| {
             let mut c = Canvas { out: String::new(), bb: [0.0; 4], ink: look.ink, hand: hand(top, false), dry };
             let (right, bottom) = grid(&mut c, &items, wide);
             (c.out, right.max(c.bb[2]), bottom.max(c.bb[3]))
         };
-        let tried = [0.35, 0.5, 0.65, 0.8, 1.0].map(|share| {
-            let wide = (share * (x1 - x0)).max(1400.0);
-            let (_, kw, kh) = key(wide, true);
-            let (kx, ky) = place(&taken, x0, x1, kw, boxes[0][1] + boxes[0][3]);
-            (wide, kw, kx, ky, ky + kh)
-        });
-        let best = tried.into_iter().min_by(|a, b| a.4.max(y1).total_cmp(&b.4.max(y1)).then(a.1.total_cmp(&b.1)));
-        if let Some((wide, kw, kx, ky, foot)) = best {
-            let _ = write!(body, "<g transform=\"translate({},{})\">{}</g>", round(kx), round(ky), key(wide, false).0);
-            (x0, x1, y1) = (x0.min(kx), x1.max(kx + kw), y1.max(foot));
-        }
+        let (wide, [kx, ky, right, foot]) = place(&taken, [x0, x1, y1], boxes[0][1] + boxes[0][3], |wide| key(wide, true));
+        let _ = write!(body, "<g transform=\"translate({},{})\">{}</g>", round(kx), round(ky), key(wide, false).0);
+        (x0, x1, y1) = (x0.min(kx), x1.max(right), y1.max(foot));
     }
     // with a little more ground at the foot: a seal pressed on the border reaches that far up
     let bb = [x0, y0, x1, y1 + 10.0];
diff --git a/src/symbol.rs b/src/symbol.rs
--- a/src/symbol.rs
+++ b/src/symbol.rs
@@ -2930,13 +2930,21 @@ fn key(units: &[Unit], tallies: &[Tally], look: &Style, (items, reading): (&[Ite
     (c.out, right.max(c.bb[2]), bottom.max(c.bb[3]))
 }
 
-/// Where a key `kw` wide stands in a chart that reaches from `x0` to `x1`: under the right of it or under
-/// its left, whichever leaves the chart less tall, two rows' clear ground below all that is `taken` there
-/// and no higher than that below `low`; under the middle, below everything, if it is wider than the chart.
-pub(crate) fn place(taken: &[[f64; 4]], x0: f64, x1: f64, kw: f64, low: f64) -> (f64, f64) {
+/// How wide a key is drawn in a chart that reaches from `x0` to `x1` and down to `y1`, and its box, as left, top, right and
+/// bottom: about a third as wide as the chart, or up to the whole of it, whichever leaves the chart least tall, and of two as
+/// tall the narrower. It stands under the right of the chart or under its left, two rows' clear ground below all that is
+/// `taken` there and no higher than that below `low`, or under the middle, below everything, if it is wider than the chart.
+/// `size` measures a key of a width: only its second and third are read, the width and the height it takes.
+pub(crate) fn place(taken: &[[f64; 4]], [x0, x1, y1]: [f64; 3], low: f64, size: impl Fn(f64) -> (String, f64, f64)) -> (f64, [f64; 4]) {
     let floor = |a: f64, b: f64| taken.iter().filter(|t| t[0] < b && t[0] + t[2] > a).map(|t| t[1] + t[3]).fold(low, f64::max) + 2.0 * DROP;
-    let places = if kw <= x1 - x0 { vec![x1 - kw, x0] } else { vec![(x0 + x1 - kw) / 2.0] };
-    places.into_iter().map(|kx| (kx, floor(kx, kx + kw))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((x0, low))
+    let tried = [0.35, 0.5, 0.65, 0.8, 1.0].map(|share| {
+        let wide = (share * (x1 - x0)).max(1400.0);
+        let (_, kw, kh) = size(wide);
+        let places = if kw <= x1 - x0 { vec![x1 - kw, x0] } else { vec![(x0 + x1 - kw) / 2.0] };
+        let (kx, ky) = places.into_iter().map(|kx| (kx, floor(kx, kx + kw))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((x0, low));
+        (wide, [kx, ky, kx + kw, ky + kh])
+    });
+    tried.into_iter().min_by(|(_, a), (_, b)| a[3].max(y1).total_cmp(&b[3].max(y1)).then((a[2] - a[0]).total_cmp(&(b[2] - b[0])))).unwrap()
 }
 
 /// Draws an order-of-battle chart of `units`, each given as its depth and its fields: every mark just
@@ -3059,24 +3067,12 @@ pub fn chart(units: &[Unit]) -> (String, [f64; 2], Vec<[f64; 4]>) {
     // images alone have nothing to explain, but may have strengths to list
     let legend = (top("legend") == "1").then(|| legend(&drawn, look)).filter(|l| !l.0.is_empty() || (0..drawn.len()).any(|i| leads(&drawn, i)));
     if let Some((items, reading)) = legend {
-        // the key goes where it leaves the chart least tall: under the right of the chart, or the left, clear
-        // of all there by two rows' ground, or under the middle of it if it is wider than the chart
-        // as wide as a third of the chart or as the whole of it, whichever leaves the chart least tall; of two
-        // as tall, the narrower
         taken.extend(boxes.iter().copied());
         let key_at = |wide: f64, dry: bool| key(&drawn, &tallies, look, (&items, reading.as_ref()), wide, dry);
         // each width is only measured, and the one chosen drawn
-        let ((wide, kw, kh), (kx, ky)) = [0.35, 0.5, 0.65, 0.8, 1.0]
-            .map(|share| {
-                let wide = (share * (x1 - x0)).max(1400.0);
-                let (_, kw, kh) = key_at(wide, true);
-                ((wide, kw, kh), place(&taken, x0, x1, kw, boxes[0][1] + boxes[0][3]))
-            })
-            .into_iter()
-            .min_by(|a, b| (a.1 .1 + a.0 .2).max(y1).total_cmp(&(b.1 .1 + b.0 .2).max(y1)).then(a.0 .1.total_cmp(&b.0 .1)))
-            .unwrap();
+        let (wide, [kx, ky, right, foot]) = place(&taken, [x0, x1, y1], boxes[0][1] + boxes[0][3], |wide| key_at(wide, true));
         let _ = write!(body, "<g transform=\"translate({},{})\">{}</g>", round(kx), round(ky), key_at(wide, false).0);
-        (x0, x1, y1) = (x0.min(kx), x1.max(kx + kw), y1.max(ky + kh));
+        (x0, x1, y1) = (x0.min(kx), x1.max(right), y1.max(foot));
     }
     let mut c = Canvas { out: String::new(), bb: [x0, y0, x1, y1], ink: look.ink, hand: hand(top, true), dry: false };
     let m = decorate(&mut c, top, look);
@@ -5082,8 +5078,9 @@ pub(crate) mod tests {
         }
         // it stands where it leaves the chart least tall: under the right, the short side, or wider than all, under the middle
         let taken = [[0.0, 0.0, 100.0, 1000.0], [400.0, 0.0, 100.0, 200.0]];
-        assert_eq!(place(&taken, 0.0, 500.0, 200.0, 100.0), (300.0, 200.0 + 2.0 * DROP));
-        assert_eq!(place(&taken, 0.0, 500.0, 600.0, 100.0), (-50.0, 1000.0 + 2.0 * DROP));
+        let at = |kw: f64| place(&taken, [0.0, 500.0, 1000.0], 100.0, |_| (String::new(), kw, 50.0)).1;
+        assert_eq!(at(200.0)[..2], [300.0, 200.0 + 2.0 * DROP]);
+        assert_eq!(at(600.0)[..2], [-50.0, 1000.0 + 2.0 * DROP]);
     }
 
     /// `cargo test gallery -- --ignored` writes target/gallery.html: every folk against a spread
~~~

### Patch 18: Family trees: code for frames with gaps removed

~~~diff
diff --git a/src/lineage.rs b/src/lineage.rs
--- a/src/lineage.rs
+++ b/src/lineage.rs
@@ -279,11 +279,6 @@ fn draw(get: &dyn Fn(&str) -> String, (fill, ink): &(String, String), most: usiz
     let pts = points(frame.d);
     let [x0, y0, x1, y1] = pts.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]);
     let mut c = Canvas { out: String::new(), bb: [x0, y0, x1, y1], ink, hand: hand(get, false), dry: false };
-    // a frame cut with gaps has no closed outline to fill, so it is filled across them, as a unit's is
-    if !frame.d.contains('Z') {
-        let whole = c.place(&format!("{} Z", frame.d.replace(" M", " L")), 1.0, 0.0, 0.0, 0.0);
-        let _ = write!(c.out, "<path d=\"{whole}\" fill=\"{fill}\"/>");
-    }
     let (d, dash) = (c.place(frame.d, 1.0, 0.0, 0.0, 2.5), if status == "uncertain" { dashes(&pts) } else { String::new() });
     let _ = write!(c.out, "<path d=\"{d}\" fill=\"{fill}\" stroke=\"{ink}\" stroke-width=\"5\"{dash}/>");
     for (x, y) in tips(&pts, 5.0) {
diff --git a/src/packs.rs b/src/packs.rs
--- a/src/packs.rs
+++ b/src/packs.rs
@@ -132,6 +132,7 @@ mod tests {
             for (id, _) in pack.frames {
                 let frame = frames.into_iter().flatten().find(|f| f.id == *id).unwrap_or_else(|| panic!("{}: no frame {id}", pack.mode));
                 holds("folk", id, &[frame.d]);
+                assert!(frame.d.contains('Z'), "{id}: a frame with gaps is not filled on a tree");
             }
             for (id, _) in pack.icons {
                 let icon = icons.into_iter().flatten().find(|i| i.id == *id).unwrap_or_else(|| panic!("{}: no icon {id}", pack.mode));
~~~

### Patch 19: Page: shared code for clicks, lookups and redrawing

~~~diff
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -223,7 +223,7 @@ fn main() {
         if key.alt_key() || key.ctrl_key() || key.meta_key() {
             return;
         }
-        let on = key.target().and_then(|t| t.dyn_into::<Element>().ok()).is_some_and(|t| t.matches("label[hidden] > :checked").unwrap_or(false));
+        let on = target(key).is_some_and(|t| t.matches("label[hidden] > :checked").unwrap_or(false));
         if let (true, Ok(Some(tile))) = (on, page.form.query_selector(to)) {
             key.prevent_default();
             let tile: HtmlElement = tile.unchecked_into();
@@ -323,7 +323,7 @@ fn main() {
             }
             *page.hosts.borrow_mut() = symbol::shift(&hosts, gone, new);
             page.carry();
-            page.changed(at);
+            page.changed(at..at + 1);
         });
     }
     on("examples-menu", "toggle", |page| {
@@ -341,8 +341,7 @@ fn main() {
         let tree = PAGE.with(|page| page.doc.get_element_by_id(id).unwrap());
         // the chart is not drawn again for this: it has not changed, and its targets keep the keyboard's place
         hear(&tree, "change", move |page, event| {
-            let picked: Option<usize> = event.target().and_then(|t| t.dyn_into::<Element>().ok()?.get_attribute("value")?.parse().ok());
-            if let Some(i) = picked {
+            if let Some(i) = number(&event, "value") {
                 // a change still waiting to be noted is noted with the unit it was made to
                 if page.timer.get() != 0 {
                     page.record(&page.now());
@@ -387,10 +386,10 @@ fn main() {
     }
     let checks = PAGE.with(|page| page.doc.get_element_by_id("checks").unwrap());
     hear(&checks, "click", |page, event| {
-        let Some(i) = event.target().and_then(|t| t.dyn_into::<Element>().ok()?.get_attribute("data-override")?.parse::<usize>().ok()) else { return };
+        let Some(i) = number(&event, "data-override") else { return };
         let fields = set(&page.units.borrow()[i].1, "override", "1");
         page.units.borrow_mut()[i].1 = fields;
-        page.changed(i);
+        page.changed(i..i + 1);
     });
     on("copy-look", "click", |page| {
         *page.copied.borrow_mut() = Some(symbol::wear("", &page.units.borrow()[page.at.get()].1));
@@ -420,7 +419,7 @@ fn main() {
     hear(&doc, "keydown", |page, event| {
         let Some(key) = event.dyn_ref::<web_sys::KeyboardEvent>() else { return };
         // in a field of text or numbers the keys undo the typing, as they do anywhere
-        let typing = key.target().and_then(|t| t.dyn_into::<Element>().ok()).is_some_and(|t| t.matches("input:is([type=text], [type=search], [type=number]), textarea").unwrap_or(false));
+        let typing = target(key).is_some_and(|t| t.matches("input:is([type=text], [type=search], [type=number]), textarea").unwrap_or(false));
         if typing || key.alt_key() || !(key.ctrl_key() || key.meta_key()) {
             return;
         }
@@ -451,17 +450,15 @@ fn main() {
     });
     let kept = PAGE.with(|page| page.doc.get_element_by_id("kept-units").unwrap());
     hear(&kept, "click", |page, event| {
-        let Some(button) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
-        let number = |k: &str| button.get_attribute(k).and_then(|i| i.parse::<u32>().ok());
-        if let Some(i) = number("data-add") {
-            let (file, depth) = (page.kept.borrow().get(i), page.units.borrow()[page.unit()].0 + 1);
+        if let Some(i) = number(&event, "data-add") {
+            let (file, depth) = (page.kept.borrow().get(i as u32), page.units.borrow()[page.unit()].0 + 1);
             page.add(page.units_of(&file, depth));
-        } else if let Some(i) = number("data-forget") {
+        } else if let Some(i) = number(&event, "data-forget") {
             // nothing brings a deleted unit back, and Delete stands beside Add
             if !page.win.confirm_with_message("Delete this unit from the library? This can't be undone.").unwrap_or(false) {
                 return;
             }
-            let rest: Array = page.kept.borrow().iter().enumerate().filter(|(j, _)| *j as u32 != i).map(|(_, file)| file).collect();
+            let rest: Array = page.kept.borrow().iter().enumerate().filter(|(j, _)| *j != i).map(|(_, file)| file).collect();
             *page.kept.borrow_mut() = rest;
             page.shelve(true);
         }
@@ -559,14 +556,12 @@ fn main() {
     });
     let rack = PAGE.with(|page| page.doc.get_element_by_id("own-pad-marks").unwrap());
     hear(&rack, "click", |page, event| {
-        let Some(button) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
-        let number = |k: &str| button.get_attribute(k).and_then(|i| i.parse::<usize>().ok());
-        if let Some(i) = number("data-add") {
+        if let Some(i) = number(&event, "data-add") {
             let mark = page.marks.borrow().get(i).cloned();
             if let Some(mark) = mark {
                 page.put(&mark);
             }
-        } else if let Some(i) = number("data-forget").filter(|&i| i < page.marks.borrow().len()) {
+        } else if let Some(i) = number(&event, "data-forget").filter(|&i| i < page.marks.borrow().len()) {
             // nothing brings a deleted drawing back, and Delete stands beside Use
             if page.win.confirm_with_message("Delete this drawing from the library? Symbols that already use it are not affected.").unwrap_or(false) {
                 page.marks.borrow_mut().remove(i);
@@ -576,7 +571,7 @@ fn main() {
     });
     // an example, the other mode or a new chart opens at once: a change still waiting to be saved is saved first, for Back
     hear(&doc, "click", |page, event| {
-        let link = event.target().and_then(|t| t.dyn_into::<Element>().ok()?.closest("#examples a, .modes a, #reset").ok()?);
+        let link = target(&event).and_then(|t| t.closest("#examples a, .modes a, #reset").ok()?);
         if link.is_some() {
             page.win.clear_timeout_with_handle(page.timer.get());
             page.save();
@@ -853,9 +848,17 @@ fn suggest(doc: &Document, id: &str, values: impl IntoIterator<Item = String>) {
 
 /// Runs `act` whenever `event` reaches the element with this id.
 fn on(id: &str, event: &str, act: impl Fn(&Page) + 'static) {
-    let heard = Closure::<dyn FnMut()>::new(move || PAGE.with(&act));
-    PAGE.with(|page| page.doc.get_element_by_id(id).unwrap().add_event_listener_with_callback(event, heard.as_ref().unchecked_ref()).unwrap());
-    heard.forget();
+    hear(&PAGE.with(|page| page.doc.get_element_by_id(id).unwrap()), event, move |page, _| act(page));
+}
+
+/// The element that an event came from.
+fn target(event: &web_sys::Event) -> Option<Element> {
+    event.target()?.dyn_into().ok()
+}
+
+/// The number that the element an event came from has in its attribute `name`: which unit, or which one of the library.
+fn number(event: &web_sys::Event, name: &str) -> Option<usize> {
+    target(event)?.get_attribute(name)?.parse().ok()
 }
 
 /// The units kept in this browser, as it holds them now. What it holds is a stranger's to the page as
@@ -932,11 +935,6 @@ fn note((links, at): &mut (Vec<(String, usize)>, usize), link: &str, picked: usi
     }
 }
 
-/// A unit's fields once it is attached to the unit named `to`, or to none.
-fn attached(fields: &str, to: &str) -> String {
-    set(fields, "attachedto", to)
-}
-
 /// Says that the units with these names, one or more, are attached no longer, as the units they were attached to, `hosts` of
 /// them, were deleted.
 fn parted(names: &[String], hosts: usize) -> String {
@@ -1274,9 +1272,9 @@ impl Page {
         self.chart();
     }
 
-    /// Shows a change to the chart's units, with unit `at` picked, and saves it.
-    fn changed(&self, at: usize) {
-        self.pick(at);
+    /// Shows a change to the chart's units, of which `units` pass through the form and the first is picked, and saves it.
+    fn changed(&self, units: Range<usize>) {
+        self.pass(units);
         self.draw();
         self.show(None);
         self.later();
@@ -1307,9 +1305,7 @@ impl Page {
         let preview = self.doc.get_element_by_id("preview").unwrap();
         preview.set_inner_html(&svg);
         preview.set_attribute("style", &format!("background:{}", symbol::paper(&get))).unwrap();
-        if let Some(heading) = self.doc.get_element_by_id("unit-name") {
-            heading.set_text_content(Some(&name));
-        }
+        self.doc.get_element_by_id("unit-name").unwrap().set_text_content(Some(&name));
         self.export(0, &symbol::dress(&svg, &get), &symbol::slug(&words));
     }
 
@@ -1322,7 +1318,7 @@ impl Page {
         }
         let addresses = read(&self.units.borrow(), |list| symbol::addresses(list, &hosts));
         for (unit, to) in self.units.borrow_mut().iter_mut().zip(addresses).filter(|(_, to)| !to.is_empty()) {
-            unit.1 = attached(&unit.1, &to);
+            unit.1 = set(&unit.1, "attachedto", &to);
         }
     }
 
@@ -1334,7 +1330,7 @@ impl Page {
         for (i, unit) in self.units.borrow_mut().iter_mut().enumerate().filter(|(i, _)| !gone.contains(i)) {
             if let Some(host) = hosts[i].filter(|host| gone.contains(host)) {
                 names.push(symbol::who(&reader(&unit.1, &look)));
-                unit.1 = attached(&unit.1, "");
+                unit.1 = set(&unit.1, "attachedto", "");
                 if !to.contains(&host) {
                     to.push(host);
                 }
@@ -1526,7 +1522,7 @@ impl Page {
     /// Starts to drag the symbol whose target on chart `pane` `event` comes from, and picks its unit. What follows the
     /// pointer is that chart's own picture, cut to that symbol.
     fn grab(&self, pane: usize, event: &DragEvent) {
-        let label = event.target().and_then(|t| t.dyn_into::<Element>().ok());
+        let label = target(event);
         let input = label.as_ref().and_then(|label| label.first_element_child()?.dyn_into::<HtmlElement>().ok());
         let (Some(label), Some(input), Some(data)) = (label, input, event.data_transfer()) else { return };
         let unit = input.get_attribute("value").and_then(|v| v.parse().ok()).unwrap_or(usize::MAX);
@@ -1596,11 +1592,11 @@ impl Page {
             Ok(said) => {
                 for (i, to) in said {
                     let unit = &mut self.units.borrow_mut()[i].1;
-                    *unit = attached(unit, &to);
+                    *unit = set(unit, "attachedto", &to);
                 }
             }
         }
-        self.changed(moved[0]);
+        self.changed(moved[0]..moved[0] + 1);
     }
 
     /// Lists the echelons under the one chosen for a template, each with how many of it go under each unit above.
@@ -1633,10 +1629,7 @@ impl Page {
         let units: Vec<_> = units.into_iter().map(|(depth, level)| (depth, set(if depth == 0 { &first } else { &blank }, "size", &sizes[level]))).collect();
         let all = 0..units.len();
         *self.units.borrow_mut() = units;
-        self.pass(all);
-        self.draw();
-        self.show(None);
-        self.later();
+        self.changed(all);
         // the button that opened the panel is gone, so the keyboard goes to the chart
         let _ = self.doc.get_element_by_id("template").unwrap().unchecked_into::<HtmlElement>().hide_popover();
         if let Ok(Some(unit)) = self.doc.query_selector("#tree input:checked") {
@@ -1751,9 +1744,9 @@ impl Page {
         };
         let at = order.iter().position(|o| o.1 == self.at.get()).unwrap();
         let fields = |i: usize| self.units.borrow()[i].1.clone();
-        let units = order.into_iter().map(|(depth, i, to)| (depth, if to.is_empty() { fields(i) } else { attached(&fields(i), &to) })).collect();
+        let units = order.into_iter().map(|(depth, i, to)| (depth, if to.is_empty() { fields(i) } else { set(&fields(i), "attachedto", &to) })).collect();
         *self.units.borrow_mut() = units;
-        self.changed(at);
+        self.changed(at..at + 1);
     }
 
     /// Dresses the picked unit in a look, as a unit's fields hold it, and draws it so. The form is set by
@@ -1923,7 +1916,7 @@ impl Page {
     /// Shows a message on the page, where the browser's own alert would stop it: over every panel, read out
     /// once by a screen reader, and kept until the next click or edit. A second in the same step joins the first.
     fn say(&self, text: &str) {
-        let Some(region) = self.doc.get_element_by_id("message") else { return };
+        let region = self.doc.get_element_by_id("message").unwrap();
         let had = region.text_content().unwrap_or_default();
         self.raise();
         // a drag clears no message, so the save after it may find the same one still there
@@ -1942,11 +1935,9 @@ impl Page {
     /// Opens the message's region, or brings it above a panel opened since. A browser without popovers
     /// shows it where it lies in the page, under the chart.
     fn raise(&self) {
-        if let Some(region) = self.doc.get_element_by_id("message") {
-            let region: &web_sys::HtmlElement = region.unchecked_ref();
-            let _ = region.hide_popover();
-            let _ = region.show_popover();
-        }
+        let region: HtmlElement = self.doc.get_element_by_id("message").unwrap().unchecked_into();
+        let _ = region.hide_popover();
+        let _ = region.show_popover();
     }
 
     /// Says that the pad holds no more.
@@ -1987,9 +1978,7 @@ impl Page {
 
     /// Draws the pad as it stands.
     fn ruled(&self) {
-        if let Some(grid) = self.doc.get_element_by_id("own-pad-grid") {
-            grid.set_inner_html(&ruling(&self.pad.borrow(), self.pen.get()));
-        }
+        self.doc.get_element_by_id("own-pad-grid").unwrap().set_inner_html(&ruling(&self.pad.borrow(), self.pen.get()));
     }
 
     /// Draws the pad afresh, and wears what it holds where its choice says.
@@ -2066,9 +2055,7 @@ impl Page {
                 "<span>{svg}<span><button type=\"button\" form=\"own-pad\" data-add=\"{i}\" aria-label=\"Use saved drawing {n}\">Use</button><button type=\"button\" form=\"own-pad\" data-forget=\"{i}\" aria-label=\"Delete saved drawing {n}\">Delete</button></span></span>"
             );
         }
-        if let Some(rack) = self.doc.get_element_by_id("own-pad-marks") {
-            rack.set_inner_html(&html);
-        }
+        self.doc.get_element_by_id("own-pad-marks").unwrap().set_inner_html(&html);
     }
 
     /// A link with its pictures put away in the browser, as the address keeps them. A picture the browser
@@ -2223,10 +2210,7 @@ impl Page {
         }
         *self.hosts.borrow_mut() = symbol::shift(&hosts, stop..stop, more);
         self.carry();
-        self.pass(stop..stop + more);
-        self.draw();
-        self.show(None);
-        self.later();
+        self.changed(stop..stop + more);
     }
 
     /// Adds the unit of a file saved as JSON, and all under it, under the picked unit.
~~~

### Patch 20: Page: one drawing pad and one Image section for units and persons

~~~diff
diff --git a/index.html b/index.html
--- a/index.html
+++ b/index.html
@@ -434,7 +434,7 @@ addEventListener('error', e => {
       </div>
     </section>
 
-    <section class="part">
+    <section class="part" id="shared-image">
       <h2>Image</h2>
       <div class="wide pad-actions">
         <button type="button" id="image-choose" aria-describedby="hint-image"><svg class="icon" aria-hidden="true"><use href="#i-image"/></svg>Choose image…</button>
@@ -442,7 +442,7 @@ addEventListener('error', e => {
         <!-- set by the script. Not type="hidden", as resetting the form would not clear it -->
         <input type="text" name="image" id="image" maxlength="240" hidden>
       </div>
-      <small class="hint wide" id="hint-image" aria-hidden="true">A PNG, JPEG or WebP image, for example a portrait or a photo of a miniature, drawn above the symbol or in its place. Links don't include images, so share the chart file instead.</small>
+      <small class="hint wide" id="hint-image" aria-hidden="true" data-t="A PNG, JPEG or WebP image, for example a portrait, drawn above the symbol or in its place. Links don't include images, so share the tree file instead.">A PNG, JPEG or WebP image, for example a portrait or a photo of a miniature, drawn above the symbol or in its place. Links don't include images, so share the chart file instead.</small>
       <div class="wide checks"><label><input type="checkbox" name="imageonly" value="1"> Replace the symbol and labels with the image</label></div>
     </section>
 
@@ -541,6 +541,8 @@ addEventListener('error', e => {
         <div class="grid">
           <label>Use the drawing as <select id="own-pad-to" form="own-pad"><option value="emblem">Unit icon</option><option value="badge">Unit badge</option><option value="crestown">Chart crest</option></select></label>
         </div>
+        <!-- the Family tree tab takes this part, and the Image section, into the form of a person -->
+        <div id="shared-pad">
         <div id="own-pad-grid" tabindex="0" aria-label="Drawing pad. Click to add a point. Press Enter to end a line."></div>
         <p class="note">Click to add points. Click the first point to close and fill a shape. Click the last point, or press Enter, to end a line. Changes are applied immediately.</p>
         <div class="pad-actions">
@@ -548,12 +550,13 @@ addEventListener('error', e => {
           <button type="button" id="own-pad-clear" form="own-pad">Clear</button>
           <button type="button" id="own-pad-picture" form="own-pad" title="A PNG, JPEG or WebP image, scaled down to 160 pixels"><svg class="icon" aria-hidden="true"><use href="#i-image"/></svg>Use an image…</button>
           <button type="button" id="own-pad-trace" form="own-pad" title="Convert the dark shapes of an image on a light background into a drawing"><svg class="icon" aria-hidden="true"><use href="#i-trace"/></svg>Trace an image…</button>
-          <button type="button" id="own-pad-keep" form="own-pad" class="primary" title="Save the current drawing in this browser, to reuse on any unit">Save to library</button>
+          <button type="button" id="own-pad-keep" form="own-pad" class="primary" title="Save the current drawing in this browser, to reuse on any unit" data-t="Save the current drawing in this browser, to reuse on any tree or chart">Save to library</button>
           <div id="own-pad-marks" class="kept" role="group" aria-label="Saved drawings"></div>
         </div>
         <input type="file" id="own-pad-file" form="own-pad" accept="image/png,image/jpeg,image/webp" hidden>
         <label class="pad-paste">SVG path data <textarea id="own-pad-paste" form="own-pad" rows="3" placeholder="e.g. M10 10 h50 v30 C 40 50, 20 50, 10 40 z"></textarea></label>
         <div class="pad-actions"><button type="button" id="own-pad-import" form="own-pad">Use this path</button></div>
+        </div>
       </details>
     </section>
 
@@ -607,17 +610,7 @@ addEventListener('error', e => {
       <datalist id="groups"></datalist>
     </section>
 
-    <section class="part">
-      <h2>Image</h2>
-      <div class="wide pad-actions">
-        <button type="button" id="image-choose" aria-describedby="hint-image"><svg class="icon" aria-hidden="true"><use href="#i-image"/></svg>Choose image…</button>
-        <button type="button" id="image-remove">Remove image</button>
-        <!-- set by the script. Not type="hidden", as resetting the form would not clear it -->
-        <input type="text" name="image" id="image" maxlength="240" hidden>
-      </div>
-      <small class="hint wide" id="hint-image" aria-hidden="true">A PNG, JPEG or WebP image, for example a portrait, drawn above the symbol or in its place. Links don't include images, so share the tree file instead.</small>
-      <div class="wide checks"><label><input type="checkbox" name="imageonly" value="1"> Replace the symbol and labels with the image</label></div>
-    </section>
+    <div data-shared="image"></div>
 
     <section class="part">
       <h2>Place in the tree</h2>
@@ -656,19 +649,7 @@ addEventListener('error', e => {
           <label>Icon name (shown in the key) <input type="text" name="emblemname" maxlength="24" placeholder="e.g. Family crest"></label>
           <label>Use the drawing as <select id="own-pad-to" form="own-pad"><option value="emblem">Person's icon</option><option value="crestown">Tree crest</option></select></label>
         </div>
-        <div id="own-pad-grid" tabindex="0" aria-label="Drawing pad. Click to add a point. Press Enter to end a line."></div>
-        <p class="note">Click to add points. Click the first point to close and fill a shape. Click the last point, or press Enter, to end a line. Changes are applied immediately.</p>
-        <div class="pad-actions">
-          <button type="button" id="own-pad-undo" form="own-pad">Undo point</button>
-          <button type="button" id="own-pad-clear" form="own-pad">Clear</button>
-          <button type="button" id="own-pad-picture" form="own-pad" title="A PNG, JPEG or WebP image, scaled down to 160 pixels"><svg class="icon" aria-hidden="true"><use href="#i-image"/></svg>Use an image…</button>
-          <button type="button" id="own-pad-trace" form="own-pad" title="Convert the dark shapes of an image on a light background into a drawing"><svg class="icon" aria-hidden="true"><use href="#i-trace"/></svg>Trace an image…</button>
-          <button type="button" id="own-pad-keep" form="own-pad" class="primary" title="Save the current drawing in this browser, to reuse on any tree or chart">Save to library</button>
-          <div id="own-pad-marks" class="kept" role="group" aria-label="Saved drawings"></div>
-        </div>
-        <input type="file" id="own-pad-file" form="own-pad" accept="image/png,image/jpeg,image/webp" hidden>
-        <label class="pad-paste">SVG path data <textarea id="own-pad-paste" form="own-pad" rows="3" placeholder="e.g. M10 10 h50 v30 C 40 50, 20 50, 10 40 z"></textarea></label>
-        <div class="pad-actions"><button type="button" id="own-pad-import" form="own-pad">Use this path</button></div>
+        <div data-shared="pad"></div>
       </details>
     </section>
 
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -1064,6 +1064,10 @@ impl Page {
         if tree.is_some() {
             // the forms of a tree and a person take the places of those of a chart and a unit, before anything looks for one
             let forms = by_id("tree-forms").unchecked_into::<HtmlTemplateElement>().content();
+            // the drawing pad and the Image section are the same in both
+            for part in ["pad", "image"] {
+                forms.query_selector(&format!("[data-shared={part}]")).unwrap().unwrap().replace_with_with_node_1(&by_id(&format!("shared-{part}"))).unwrap();
+            }
             for id in ["look", "mark"] {
                 let form = forms.query_selector(&format!("#{id}")).unwrap().unwrap();
                 by_id(id).replace_with_with_node_1(&form).unwrap();
diff --git a/src/presets.rs b/src/presets.rs
--- a/src/presets.rs
+++ b/src/presets.rs
@@ -164,6 +164,9 @@ mod tests {
             let at = html.find(&format!("<form id=\"{id}\"")).unwrap();
             at..at + html[at..].find(end).unwrap() + end.len()
         };
+        let shared = |from: &str, to: &str| unit.split(from).nth(1).unwrap().split(to).next().unwrap();
+        let forms = &forms.replace("<div data-shared=\"pad\"></div>", shared("<div id=\"shared-pad\">", "</details>"));
+        let forms = &forms.replace("<div data-shared=\"image\"></div>", shared("id=\"shared-image\">", "</section>"));
         let tree = ["look", "mark"].iter().fold(unit.clone(), |mut page, id| {
             page.replace_range(place(&page, id), &forms[place(forms, id)]);
             page
diff --git a/style.css b/style.css
--- a/style.css
+++ b/style.css
@@ -234,7 +234,7 @@ aside .note { margin-top: var(--s-3); }
 .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(var(--col), 1fr)); gap: var(--s-3) var(--s-4); }
 /* Customise: four disclosure rows, each opening onto its fields */
 #mark details[open] { padding-bottom: var(--s-4); }
-:is(#own-colours, #own-words, #own-heraldry, #own-pad) > :not(summary) { margin-top: var(--s-4); }
+:is(#own-colours, #own-words, #own-heraldry, #own-pad) > :not(summary, #shared-pad), #shared-pad > * { margin-top: var(--s-4); }
 /* the drawing pad: the icon's box on the mark's paper, a point at every step of its grid; its ground is light in both themes (T11) */
 #own-pad-grid { max-width: var(--pad-w); }
 #own-pad-grid svg { display: block; width: 100%; height: auto; background: var(--paper); outline: var(--line) solid var(--sheet-edge); cursor: crosshair; }
~~~

### Patch 21: Help: a large picture gets a smaller PNG

~~~diff
diff --git a/index.html b/index.html
--- a/index.html
+++ b/index.html
@@ -274,7 +274,7 @@ addEventListener('error', e => {
     <li>Save chart downloads a chart file to edit or share. Open… replaces the current chart with a chart file.</li>
     <li>Your browser's Back button returns to the previous chart.</li>
     <li>Export SVG and Export PNG export the whole chart. Symbol SVG and Symbol PNG export the selected unit.</li>
-    <li>A chart is exported at the export size of its first top unit. PNG is exported at four times that resolution.</li>
+    <li>A chart is exported at the export size of its first top unit. PNG is exported at up to four times that resolution, less if the picture is large.</li>
   </ul>
   <h3>Compare two charts</h3>
   <ul>
@@ -362,7 +362,7 @@ addEventListener('error', e => {
     <li>Your tree is saved in the page address as you work. Bookmark or share the link to keep it. Links don't include images. Use Save tree to keep them. If a tree is too large for a link, a message says so. Save tree then keeps it in a file.</li>
     <li>Save tree downloads a tree file to edit or share. Open… replaces the current tree with a tree file. Chart files open on the Fantasy and 40K tabs.</li>
     <li>Export SVG and Export PNG export the whole tree. Symbol SVG and Symbol PNG export the selected person.</li>
-    <li>A tree is exported at the export size of its first person. PNG is exported at four times that resolution.</li>
+    <li>A tree is exported at the export size of its first person. PNG is exported at up to four times that resolution, less if the picture is large.</li>
   </ul>
   </div>
   <h3>Keyboard</h3>
~~~

### Patch 22: Message: a file may be too large for the storage that is left

~~~diff
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -67,7 +67,7 @@ const UNDOS: usize = 50;
 const LONGEST: usize = 2_000_000;
 
 /// What the page says of a file whose link it, or the browser, would not open.
-const TOO_LARGE: &str = "This file is too large to open.";
+const TOO_LARGE: &str = "This file is too large to open. If it contains images, the browser storage may be full or blocked.";
 
 /// What the address of the Opposition tab names as its mode: ahead of the links of two charts, each packed.
 const OPPOSITION: &str = "opposition";
~~~

### Patch 23: Messages: full storage loses the changes, not the library

~~~diff
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -2043,7 +2043,7 @@ impl Page {
         if store {
             let (storage, list) = (self.win.local_storage().ok().flatten(), marks.iter().map(|m| JsValue::from(m.as_str())).collect::<Array>());
             if storage.is_none_or(|s| JSON::stringify(&list).and_then(|text| s.set_item(MARKS, &String::from(text))).is_err()) {
-                self.say("Browser storage is full or blocked. Your saved drawings will be lost when this page closes.");
+                self.say("Browser storage is full or blocked. Changes to your saved drawings will be lost when this page closes.");
             }
         }
         let look = self.settings();
@@ -2288,7 +2288,7 @@ impl Page {
             match JSON::stringify(&kept).map(String::from) {
                 // a browser without room for them keeps them only while the page is open, which is worth knowing
                 Ok(text) if storage.is_none_or(|s| s.set_item(KEPT, &text).is_err()) => {
-                    self.say("Browser storage is full or blocked. Your library will be lost when this page closes. Use Export library to save it as a file.");
+                    self.say("Browser storage is full or blocked. Changes to your library will be lost when this page closes. Use Export library to save it as a file.");
                 }
                 Ok(_) => {}
                 // units that cannot be written as text leave what the browser holds as it is
~~~

### Patch 24: Message: why a chart with several top units isn't imported

~~~diff
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -2267,7 +2267,7 @@ impl Page {
             why.push(format!("Some units in this file weren't added ({over}). The library is full. It holds {KEEPS} units, Fantasy and Warhammer 40,000 together."));
         }
         if !taken && why.is_empty() {
-            why.push("This file has no new units for the library.".into());
+            why.push("This file has no new units for the library. A chart with several top units can't be imported. Save each one with Save unit as file, and import those files.".into());
         }
         if !why.is_empty() {
             self.say(&why.join(" "));
~~~

### Patch 25: High contrast: buttons that do nothing look like it

~~~diff
diff --git a/style.css b/style.css
--- a/style.css
+++ b/style.css
@@ -412,6 +412,7 @@ button.save[aria-disabled=true]::after { content: "Exporting…"; font-size: var
 /* dimmed by colour, as 6.4 has it: an opacity would fade the keyboard's ring on a dimmed control too */
 a[download]:not([href]), :is(a, button)[aria-disabled=true] { color: var(--ink-3); cursor: default; }
 .primary:is(a[download]:not([href]), [aria-disabled=true]) { background: transparent; border-color: var(--edge); }
+@media (forced-colors: active) { :is(a, button)[aria-disabled=true] { color: GrayText; } }
 .kept:empty { display: none; }
 #checks:empty { display: none; }
 /* the mark, the chart and the tiles keep their own colours in a forced-colours (high contrast) theme: they are pictures */
~~~

### Patch 26: Drawing pad: a role for screen readers

~~~diff
diff --git a/index.html b/index.html
--- a/index.html
+++ b/index.html
@@ -543,7 +543,7 @@ addEventListener('error', e => {
         </div>
         <!-- the Family tree tab takes this part, and the Image section, into the form of a person -->
         <div id="shared-pad">
-        <div id="own-pad-grid" tabindex="0" aria-label="Drawing pad. Click to add a point. Press Enter to end a line."></div>
+        <div id="own-pad-grid" role="group" tabindex="0" aria-label="Drawing pad. Click to add a point. Press Enter to end a line."></div>
         <p class="note">Click to add points. Click the first point to close and fill a shape. Click the last point, or press Enter, to end a line. Changes are applied immediately.</p>
         <div class="pad-actions">
           <button type="button" id="own-pad-undo" form="own-pad">Undo point</button>
~~~

### Patch 27: Tests: rules of pasted paths and traced images

~~~diff
diff --git a/src/own.rs b/src/own.rs
--- a/src/own.rs
+++ b/src/own.rs
@@ -547,6 +547,22 @@ mod tests {
             })
     }
 
+    /// Rules of import and trace that other programs' files and scans rely on.
+    #[test]
+    fn import_and_trace_keep_their_rules() {
+        // an S mirrors a C and no Q, and nothing from before a Z
+        assert_eq!(import("M0 0 Q20 40 40 0 S70 -40 80 0"), import("M0 0 Q20 40 40 0 C40 0 70 -40 80 0"));
+        assert_eq!(import("M0 0 C0 40 40 40 40 0 z S70 -40 80 0"), import("M0 0 C0 40 40 40 40 0 z C0 0 70 -40 80 0"));
+        // grey, green and orange paper is light, dark red and blue ink is dark: the eye sees green best and blue least
+        let shade = |paper: [u8; 4], ink: [u8; 4]| trace(&(0..400).flat_map(|i| if (5..15).contains(&(i % 20)) && (100..300).contains(&i) { ink } else { paper }).collect::<Vec<u8>>(), 20, 20);
+        assert_eq!(shade([136, 136, 136, 255], [120, 120, 120, 255]), Ok("M0,0 L99,0 L99,99 L0,99 Z".into()));
+        assert_eq!(shade([0, 255, 0, 255], [200, 0, 0, 255]), Ok("M0,0 L99,0 L99,99 L0,99 Z".into()));
+        assert_eq!(shade([255, 100, 0, 255], [0, 0, 255, 255]), Ok("M0,0 L99,0 L99,99 L0,99 Z".into()));
+        // no more shapes are read than a drawing holds
+        let (_, strokes) = parse(&"M0,0 L9,9 ".repeat(40), 20.0, 20.0);
+        assert_eq!(strokes.matches('M').count(), MAX_SUBPATHS);
+    }
+
     #[test]
     fn parse_fits_and_reads_back() {
         let box2 = ("M-10,-5 L10,-5 L10,5 L-10,5 Z".to_string(), String::new());
~~~

### Patch 28: README: where the font files go

~~~diff
diff --git a/README.md b/README.md
--- a/README.md
+++ b/README.md
@@ -559,7 +559,8 @@ checksum in the workflow too. Until then the build stops.
 - `src/art.rs`: the fantasy mode's artwork (frames, icons and modifiers) and the plain lettering,
   all as straight-line paths, and the categories of the unit types.
 - `src/typefaces.rs`: the carved capitals, blackletter, block capitals and rune-style capitals,
-  generated from the fonts in `fonts/` by `examples/outline_fonts.rs`.
+  generated from the fonts in `fonts/` by `examples/outline_fonts.rs`. The font files are not in the
+  repository. To run it, put them in `fonts/` under the paths listed in `FACES` in that file.
 - `src/imperial.rs`: the Warhammer 40,000 mode's frames, icons, categories, modifiers, echelons and
   themes.
 - `src/symbol.rs`: the fantasy mode's affiliations, echelons and themes, and the renderer, which
~~~

### Patch 29: README: chart files, gallery files and the list of files

~~~diff
diff --git a/README.md b/README.md
--- a/README.md
+++ b/README.md
@@ -295,7 +295,7 @@ a new tree.
 ### Tree files
 
 Save tree downloads the tree in the format of a [chart file](#chart-files), and Open… opens it. A tree
-file opens only on the Family tree tab, and a chart file only on the Fantasy and 40K tabs.
+file opens only on the Family tree tab, and a chart file only on the other tabs.
 
 - `mode` is the preset: `tree` (Warhammer Fantasy), `tree-40k` or `tree-free`.
 - `unit` is the top person, or a list of the top persons. Each person lists the persons under them as
@@ -541,7 +541,7 @@ rustup target add wasm32-unknown-unknown
 cargo install --locked trunk
 trunk serve     # http://localhost:8080
 cargo test      # checks the renderer
-cargo test gallery -- --ignored   # writes target/gallery.html and target/gallery40k.html (the artwork, and a chart in every theme), every example to target/examples/, and target/tree-gallery.html and target/tree-tiles.html (the Family tree tab)
+cargo test gallery -- --ignored   # writes target/gallery.html and target/gallery40k.html (the artwork, and a chart in every theme), every example to target/examples/, target/tree-gallery.html and target/tree-tiles.html (the Family tree tab), and target/own-*.html (customised units and their key)
 cargo run --example outline_fonts  # outlines the fonts in fonts/ into src/typefaces.rs, after changing one
 ```
 
@@ -573,7 +573,7 @@ checksum in the workflow too. Until then the build stops.
 - `src/presets.rs` and `presets/`: the example charts and trees, and the tests that check them.
 - `unit-icons/`: the 54 icons that were added to the library of 1,500 for the forces in
   `imperial-forces-categories.md`, as SVG files. The same artwork is in `src/imperial.rs`.
-- `index.html`: the page.
+- `index.html`, `style.css` and `icons.svg`: the page, its styles and the icons of its buttons.
 
 ## Credits
 
~~~

### Patch 30: Comments: one word for known limits

~~~diff
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -29,7 +29,7 @@ const PAD: [i32; 2] = [72, 48];
 const STEP: i32 = 4;
 
 /// What the browser keeps each picture under, ahead of the 16 hex digits of its hash.
-// ponytail: pictures kept so are never cleared, as the browser cannot tell which links still name one; a "forget pictures" button if storage fills.
+// shortcut: pictures kept so are never cleared, as the browser cannot tell which links still name one; a "forget pictures" button if storage fills.
 const PICTURES: &str = "order-of-battle-picture-";
 
 /// The longest side a picture is shrunk to on its way in, in pixels: for the image over a unit the first of these that makes
@@ -2064,7 +2064,7 @@ impl Page {
 
     /// A link with its pictures put away in the browser, as the address keeps them. A picture the browser
     /// will not keep (no storage, no room, or another one under its digits) stays whole in the link.
-    // ponytail: a picture worn by many units is written into every one of them here; one copy per chart if memory tells.
+    // shortcut: a picture worn by many units is written into every one of them here; one copy per chart if memory tells.
     fn stow(&self, link: &str) -> String {
         let store = self.win.local_storage().ok().flatten();
         symbol::stow(link, &mut |hex, picture| {
diff --git a/src/own.rs b/src/own.rs
--- a/src/own.rs
+++ b/src/own.rs
@@ -17,10 +17,10 @@ const MAX_IMPORT: usize = 200_000;
 /// Farthest from the origin a typed point may lie: past it a point is dropped, so that no box sum overflows.
 const FAR: f64 = 1e6;
 /// Straight runs each curve of a pasted path is cut into.
-// ponytail: a fixed count, fine at 0 to 99 once thinned; cut by curvature as `Grid::bend` does if devices get finer.
+// shortcut: a fixed count, fine at 0 to 99 once thinned; cut by curvature, as `Grid::bend` in examples/outline_fonts.rs does, if devices get finer.
 const RUNS: usize = 16;
 /// Most points of one subpath that the thinning works on: past it every second, third... is taken first.
-// ponytail: bounds the thinning's worst case, quadratic in this; a raster that big is noise anyway.
+// shortcut: bounds the thinning's worst case, quadratic in this; a raster that big is noise anyway.
 const MAX_RING: usize = 4096;
 
 /// A point.
@@ -439,7 +439,7 @@ pub fn trace(rgba: &[u8], width: usize, height: usize) -> Result<String, String>
         return Err("This image couldn't be read. Try another file.".into());
     }
     // a pixel is dark when, laid on white, it is darker than middle grey
-    // ponytail: one fixed threshold; a slider or Otsu's method if scans on grey paper come out blotched
+    // shortcut: one fixed threshold; a slider or Otsu's method if scans on grey paper come out blotched
     let dark: Vec<bool> = rgba
         .chunks_exact(4)
         .map(|p| {
diff --git a/src/symbol.rs b/src/symbol.rs
--- a/src/symbol.rs
+++ b/src/symbol.rs
@@ -25,7 +25,7 @@ pub const MAX_TEXT: usize = 48;
 pub const MAX_LABEL: usize = 240;
 /// Drawn for a character the lettering has no glyph for.
 const UNKNOWN: &str = "M1,1.5 L3,1.5 L3,4.5 L1,4.5 Z";
-/// ponytail: the accented Latin letters of European languages are written without their accents, and letters of other
+/// shortcut: the accented Latin letters of European languages are written without their accents, and letters of other
 /// scripts as the box above. Add glyphs to the fonts when a label needs them.
 #[rustfmt::skip]
 const PLAIN: &[(&str, char)] = &[
@@ -2562,7 +2562,7 @@ fn hues_differ(a: &str, b: &str) -> bool {
     let hue = |c: &str| {
         let [r, g, b] = [1, 3, 5].map(|k| u8::from_str_radix(c.get(k..k + 2).unwrap_or("00"), 16).unwrap_or(0) as f64 / 255.0);
         let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
-        // ponytail: a fixed floor for grey; weigh chroma against lightness if pale tints are misjudged
+        // shortcut: a fixed floor for grey; weigh chroma against lightness if pale tints are misjudged
         (hi - lo >= 0.1).then(|| {
             let h = if hi == r { (g - b) / (hi - lo) } else if hi == g { 2.0 + (b - r) / (hi - lo) } else { 4.0 + (r - g) / (hi - lo) };
             (h * 60.0).rem_euclid(360.0)
@@ -3371,7 +3371,7 @@ fn unescape(v: &str) -> String {
 }
 
 /// A picture's hash, as 16 hex digits: the name the browser keeps it under.
-// ponytail: FNV-1a, not a cryptographic hash; `stow` never writes over a picture kept under the same digits, so a collision only leaves a picture whole in the address.
+// shortcut: FNV-1a, not a cryptographic hash; `stow` never writes over a picture kept under the same digits, so a collision only leaves a picture whole in the address.
 fn digest(picture: &str) -> String {
     format!("{:016x}", picture.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)))
 }
@@ -3424,7 +3424,7 @@ const STARTS: &[&str] = &[
 /// A link without the fields that are as the forms start, nearly all of them blank: a form leaves a field that a link does
 /// not name as it starts. What says something by its absence stays: a box that starts ticked, as one not named is cleared,
 /// and each unit's folk, as a unit with no field at all is a fresh one.
-// ponytail: the starts are written out, not read off the forms, as links already sent rely on them; a test holds the page to them.
+// shortcut: the starts are written out, not read off the forms, as links already sent rely on them; a test holds the page to them.
 pub fn lean(link: &str) -> String {
     // these three start with something in them, so one that is blank was cleared
     let told = |f: &&str| !STARTS.contains(f) && (!f.ends_with('=') || ["legend=", "labels=", "scale="].contains(f));
~~~

### Patch 31: Clippy: six warnings

~~~diff
diff --git a/src/lineage.rs b/src/lineage.rs
--- a/src/lineage.rs
+++ b/src/lineage.rs
@@ -69,7 +69,7 @@ fn frame(mode: &str, id: &str) -> &'static Frame {
     let pack = preset(mode);
     let id = pack.frames.iter().find(|f| f.0 == id).unwrap_or(&pack.frames[0]).0;
     let other = if pack.base == "40k" { art::FRAMES } else { imperial::SERVICES };
-    let tables = [kit(mode).frames, &imperial::APP6[..], other];
+    let tables = [kit(mode).frames, imperial::APP6, other];
     tables.into_iter().flatten().find(|f| f.id == id).unwrap_or(&kit(mode).frames[0])
 }
 
diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -2466,7 +2466,7 @@ mod tests {
         for d in ["M1,0", "M0,0 L76,0", "M-4,0", "M+4,0", "M04,0", "M0,0  L4,4", "L4,4", "M0,0 Z Z", "M0,0 Z L4,4", "Z", "M0,0 L4,4 C8,8", "M1e999,0", "MNaN,0", "M0,0,4", "<svg>", "data:image/png;base64,AAAA", "picture:0123456789abcdef", &many] {
             assert_eq!(drawn(d), None, "{d}");
         }
-        assert_eq!(drawn(&"M0,0 ".repeat(own::MAX_SUBPATHS + 1).trim_end().to_string()), None, "more shapes than a mark holds");
+        assert_eq!(drawn("M0,0 ".repeat(own::MAX_SUBPATHS + 1).trim_end()), None, "more shapes than a mark holds");
     }
 
     /// Undo goes back over the last fifty changes, each with the unit that was picked, and a change after an undo ends what
diff --git a/src/own.rs b/src/own.rs
--- a/src/own.rs
+++ b/src/own.rs
@@ -41,7 +41,7 @@ impl Sub {
 
     /// Width plus height of its bounding box: the smallest are dropped first.
     fn extent(&self) -> f64 {
-        let [x0, y0, x1, y1] = bounds(&[self.clone()]);
+        let [x0, y0, x1, y1] = bounds(std::slice::from_ref(self));
         x1 - x0 + y1 - y0
     }
 
@@ -408,7 +408,7 @@ pub fn import(d: &str) -> Result<String, String> {
             b'H' => pen.to((base.0 + v[0], at.1)),
             b'V' => pen.to((at.0, base.1 + v[0])),
             b'C' | b'S' => {
-                let (b, c, p) = if cmd.to_ascii_uppercase() == b'C' { (pt(0), pt(2), pt(4)) } else { (mirror(b'C'), pt(0), pt(2)) };
+                let (b, c, p) = if cmd.eq_ignore_ascii_case(&b'C') { (pt(0), pt(2), pt(4)) } else { (mirror(b'C'), pt(0), pt(2)) };
                 pen.bend(|t| {
                     let (k0, k1, k2, k3) = ((1.0 - t).powi(3), 3.0 * t * (1.0 - t).powi(2), 3.0 * t * t * (1.0 - t), t.powi(3));
                     (k0 * at.0 + k1 * b.0 + k2 * c.0 + k3 * p.0, k0 * at.1 + k1 * b.1 + k2 * c.1 + k3 * p.1)
@@ -416,7 +416,7 @@ pub fn import(d: &str) -> Result<String, String> {
                 next = Some((b'C', c));
             }
             _ => {
-                let (b, p) = if cmd.to_ascii_uppercase() == b'Q' { (pt(0), pt(2)) } else { (mirror(b'Q'), pt(0)) };
+                let (b, p) = if cmd.eq_ignore_ascii_case(&b'Q') { (pt(0), pt(2)) } else { (mirror(b'Q'), pt(0)) };
                 pen.bend(|t| {
                     let (k0, k1, k2) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
                     (k0 * at.0 + k1 * b.0 + k2 * p.0, k0 * at.1 + k1 * b.1 + k2 * p.1)
diff --git a/src/symbol.rs b/src/symbol.rs
--- a/src/symbol.rs
+++ b/src/symbol.rs
@@ -6188,7 +6188,7 @@ pub(crate) mod tests {
         let dressed = "folk=dwarf&icon=lord&size=army&fill=custom&colour=#2a3f7e&colourname=Clan Ironhand&livery=perpale&colour2=#c0392b&rim=double&hatch=crossed&charge=custom&chargecolour=#f4ecd8";
         let anvil = format!("folk=dwarf&icon=foot&size=regiment&sizetext=CLAN&pips=3&pip=rune&emblem={device}&emblemname=The Anvil");
         let badged = format!("folk=dwarf&icon=crossbows&badge={BADGE}&badgename=Clan Ironhand&pips=2&pip=rune&rim=heavy");
-        let unnamed = format!("folk=dwarf&icon=spears&emblem=M0,0 L9,9 L0,9 Z&livery=perpale&colour2=#c0392b");
+        let unnamed = "folk=dwarf&icon=spears&emblem=M0,0 L9,9 L0,9 Z&livery=perpale&colour2=#c0392b".to_string();
         let pictured = format!("folk=dwarf&icon=foot&emblem={PNG}&emblemname=Banner&hatch=upright");
         let tree = [(0, dressed), (1, anvil.as_str()), (1, badged.as_str()), (1, unnamed.as_str()), (1, pictured.as_str())];
         let (items, checked) = keyed("", &tree);
~~~

### Patch D1: improvement.md removed

~~~diff
diff --git a/src/presets.rs b/src/presets.rs
--- a/src/presets.rs
+++ b/src/presets.rs
@@ -415,8 +415,8 @@ mod tests {
         assert_eq!([lean("mode="), lean("mode=40k")], ["", "mode=40k"]);
     }
 
-    /// Every element the page's code looks up is in index.html, in the form the code expects (improvement.md
-    /// 3.1), on the tabs of the unit charts and on the Family tree tab. The code unwraps each lookup and the build aborts on a
+    /// Every element the page's code looks up is in index.html, in the form the code expects,
+    /// on the tabs of the unit charts and on the Family tree tab. The code unwraps each lookup and the build aborts on a
     /// panic, so one missing hook is a blank page with nothing on screen.
     #[test]
     fn every_hook_is_on_the_page() {
diff --git a/style.css b/style.css
--- a/style.css
+++ b/style.css
@@ -246,7 +246,7 @@ h1 { display: flex; flex: none; align-items: center; gap: var(--s-3); }
 .wordmark { flex: none; width: auto; height: var(--wordmark); }
 .wordmark.grim-only { height: var(--wordmark-40k); }
 .h1-words { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
-/* top to bottom: the bars, the chart's settings, the chart, its checks, the unit editor, the footer (improvement.md 6.5) */
+/* top to bottom: the bars, the chart's settings, the chart, its checks, the unit editor, the footer */
 #chart > *, main, footer { width: min(var(--page), 100% - 2 * var(--gutter)); margin-left: auto; margin-right: auto; }
 /* the app bar and the toolbar span the window and stick to its top together, each one row of its own height */
 .bars { position: sticky; top: 0; z-index: 2; background: var(--surface); }
@@ -402,7 +402,7 @@ footer { margin-top: var(--s-7); padding: var(--s-4) 0 var(--s-6); border-top: v
   .appbar .fold > summary { padding: 0 var(--s-2); }
 }
 
-/* ---- behaviour (improvement.md 3.3): these rules do work that would otherwise be code. Restyle around them; keep what they do ---- */
+/* ---- behaviour: these rules do work that would otherwise be code. Restyle around them; keep what they do ---- */
 /* a PNG being painted */
 button.save[aria-disabled=true] { cursor: progress; }
 /* and says so: its own words give way to "Exporting…" until it is done, in both modes */
~~~

### Patch D2: unit-icons removed

~~~diff
diff --git a/README.md b/README.md
--- a/README.md
+++ b/README.md
@@ -571,8 +571,6 @@ checksum in the workflow too. Until then the build stops.
 - `src/packs.rs`: the presets of the Family tree tab.
 - `src/main.rs`: connects the page to the renderers.
 - `src/presets.rs` and `presets/`: the example charts and trees, and the tests that check them.
-- `unit-icons/`: the 54 icons that were added to the library of 1,500 for the forces in
-  `imperial-forces-categories.md`, as SVG files. The same artwork is in `src/imperial.rs`.
 - `index.html`, `style.css` and `icons.svg`: the page, its styles and the icons of its buttons.
 
 ## Credits
~~~
