# Fix list from the audit of 2026-12-24

A work brief for a multi-agent Claude Code session. Written 2026-12-24 against commit `c05edc3` on
`main`, the version that is live. Line numbers are for that commit. Functions are named as well,
because lines move.

**How to read this.** The session that runs the work (the orchestrator) reads all of it. An agent
given one lane reads sections 2, 3 and 5, the row of that lane in section 4, the entries of section 6
for its findings, the note on field names at the head of section 7, the findings of that lane, and
section 9.

Contents: 1 where this comes from · 2 rules · 3 traps · 4 the plan · 5 gates · 6 decisions for the
user · 7 the twenty findings · 8 ten smaller findings · 9 dropped as false · 10 checked and found
sound · 11 not checked · 12 progress

## 1. Where this comes from

An audit of the whole repo. Eight reviewers read and ran the code: native tests in scratch copies, and
the release build in headless Chrome. Six verifiers tried to refute their findings. The lead session
then checked each finding against the code. No code was changed.

- 40 findings came back. Two were false (section 9). Twenty-eight are merged into the twenty of
  section 7. Ten smaller ones are in section 8.
- The proofs (scratch tests, browser scripts, logs) were in a temporary folder that does not last. So
  every fix starts by proving its case again, as a test that fails before the fix.
- "Tried" in a finding means the fix was built in a scratch copy and the tests passed there. Nothing
  in this file is applied.
- Baseline at `c05edc3`: `cargo test` runs 41 tests and all pass. Six more are picture galleries that
  run on request. The last eight deploys were green.
- Load assumed: one person in one tab, charts up to the cap of 500 units, and damaged or hostile
  links and files.

## 2. Rules for every agent

1. **Prove it first.** Write the test (or the browser check) that shows the case and fails at
   `c05edc3`. Then fix. Then see it pass. A fix without such a test is not done. Text-only changes
   need none. Two kinds of finding differ:
   - Findings 14, 15 and 16 only add or mend a test, and the code is right today. See the new test
     fail with the change the finding names made to the code (for 14, to the example file), then take
     that change out. Never commit such a change.
   - Where nothing can fail before the change (the `num` test of 11, the workflow half of 13, 18, the
     `Cargo.toml` and `changed` items of 20), run the check the finding names after the change and
     say so in the report.
2. **Smallest fix that works.** Start from the fix written in the finding. If it proves wrong, say why
   in your report and use the next smallest. No new dependency, layer, option or setting.
3. **Stay in your lane.** Edit only the files of your lane (section 4). Two agents never write the
   same file at the same time. If a fix needs a line in another lane's file, put that line in your
   report and the orchestrator passes it on.
4. **Grep every caller** of a function before you change what it takes or returns.
5. **Words a user reads** (the page, messages, README, Help): plain application wording and standard
   military terms. Use the labels the page uses ("Save chart", "Open…", "Attached to"). The
   orchestrator makes all changes to `README.md` and to the Help panel in `index.html` at the end,
   from the "docs to change" list of each lane's report.
6. **Keep a notes file** at `target/notes-<lane>.md` in your worktree (git ignores `target/`) and add
   to it after every finding you finish. Keep each browser check as a Node script under
   `target/checks/` there and name it in the report. Neither is committed.
7. **Commit on your lane branch**, one commit per finding. Never push. Never touch `main`. The
   orchestrator merges the lanes and asks the user before pushing: a push to `main` publishes the
   public site.
8. **Leave section 9 alone.** Those are not bugs.

## 3. Traps

- **Trunk** fails on this machine unless `NO_COLOR=true` is set for the command:
  `NO_COLOR=true trunk build --release --public-url ./`.
- **Tests:** set `CARGO_PROFILE_TEST_OPT_LEVEL=1` for local runs. The suite then takes about 11 s
  after the first build, not 45 s. The build on GitHub runs plain `cargo test` (no optimisation), so
  keep each new test to a few seconds there too. Never share one `target` folder between two copies
  of the repo.
- **Native tests reach plain functions only.** `cargo test` builds for the desktop. Code that calls
  the browser (`web_sys`, `JsValue`, anything in `impl Page`) cannot run there. To test such a rule,
  move it into a plain function. To check page behaviour, use a real browser.
- **Worktrees:** make each lane's worktree by hand from the working branch, beside the repo folder
  and not inside it: `git worktree add ../oob-lane-a -b fix-audit-a fix-audit`. The Agent tool's
  worktree isolation starts from `main`, not from the working branch.
- **Dev server:** do not start a second `trunk serve` on the same folder as another session. For
  browser checks, build a release and serve its `dist` folder with a plain static server on a free
  port.
- **Real browsers:** drive headless Chrome (DevTools protocol) and Firefox (WebDriver BiDi) from plain
  Node scripts, each with a throwaway profile. Stop only the processes you started, by process id,
  never by name. The page redraws 120 ms after a change and writes the address 300 ms after it, so
  wait for both. A Rust panic shows in the console as `RuntimeError: unreachable`, and every handler
  is dead after it.
- **Links are cleaned on load.** `main()` runs `pick` on every unit (`src/main.rs` L147-149), and
  `pick` rewrites the unit through the form. Keys the form does not have (`alike`, `units`, `total`,
  `totalkit`, `leads`) never reach the renderer. Do not trust a native test that copies one line of
  `src/main.rs`: check a page-level claim in a real browser.
- **The release build** has `panic = "abort"`: a panic kills the page until reload, and the chart in
  the address replays it. Integer overflow wraps there, and panics in tests.
- **Usage:** run two lanes at a time at high effort, not more. The audit's 14 agents used half of a
  5-hour usage window.

## 4. The plan

**Roles.** The orchestrator is the session the user talks to. It owns the branch `fix-audit`, the
merges, `README.md`, the Help panel, section 12 of this file and every question to the user. A lane
agent works in one worktree on one lane branch and edits only that lane's files. A reviewer reads
and runs, and commits nothing.

**Steps.**

1. Branch `fix-audit` from `main`. If `main` has moved past `c05edc3`, find each place by function
   name, not by line.
2. One commit on `fix-audit`: make `MAX_UNPACKED` in `src/symbol.rs` (L2936) `pub`. Lane B1 needs it
   for finding 4, and lane A owns that file in round 1.
3. Round 1: make two worktrees from `fix-audit` and start lanes A and B1 together, each with the lane
   brief below.
4. When a lane reports: read the diff, run the lane gates yourself in that worktree, then merge the
   lane branch into `fix-audit`. A report is not proof. For a finding whose test is a browser check,
   build the release in that worktree and run the lane's script yourself. Copy the scripts out
   before the worktree is removed: Reviewer 2 runs them on the merged branch.
5. Round 2: make two worktrees from the merged `fix-audit` and start lanes B2 and C together. Lane B2
   is best given to the agent that did B1, by a follow-up message: it already knows the file.
6. Round 3: two reviewers on the merged branch (below). Take their findings one file at a time: make
   a fresh worktree from the merged `fix-audit`, give the finding to the agent that wrote the code,
   run the gates, merge, then the next. Two agents never hold `src/main.rs` or `src/symbol.rs` at
   once.
7. Make the docs changes (rule 5), run the final gates, fill in section 12, and ask the user before
   merging to `main` and pushing. After the push, see that the deploy is green and the live page
   loads, and read the build log for finding 18.

| Round | Lane | Files it may edit | Findings, in order |
| --- | --- | --- | --- |
| 1 | A | `src/symbol.rs` | 1, 17, 9, 5, 11, and parts a, b, c of 16 |
| 1 | B1 | `src/main.rs` | 3, 4, 8, 12 |
| 2 | B2 | `src/main.rs`, `src/symbol.rs` (lane A is merged by then) | 2, 6, 7, part d of 16, 10, 15, the ready mark of 13, the page title of 19, the `changed` method of 20 |
| 2 | C | `.github/workflows/pages.yml`, `src/presets.rs`, `Cargo.toml`, `index.html` (the `<head>` only), `PONYTAIL.md` | the workflow half of 13, 14, 18, the two meta lines of 19, the feature line and the old report of 20 |
| 3 | Review | none | the merged branch |

- Finding 13 has two halves: the mark in `main()` (lane B2) and the check in the workflow (lane C).
  Both must be merged before any push, or the deploy check fails.
- The ten smaller findings (section 8) are a second pass with the same lanes. Ask the user before
  starting them.

**Lane brief.** Give each lane agent this, with the blanks filled in:

> You are lane ___ of the fix list in `FIX.md` at the repo root. Read sections 2, 3 and 5, the row of
> your lane in section 4, the note on field names at the head of section 7, findings ___ in section
> 7 with the entries of section 6 for them, and section 9. The user decided: ___. "Tried" in a
> finding means the fix was built in a scratch copy that no longer exists. Work in the worktree ___
> on branch ___. Edit only ___. Take the findings in the order given. For each one: write the test
> or check that rule 1 asks for, make the fix, run the lane gates, commit. Do not push. Report for
> each finding: what changed (file and function), the test added and how you saw it fail, the script
> of each browser check, what you did not do and why, and the docs to change. Say plainly if a
> finding turned out wrong.

**Reviewers.** Give them the diff and this file, not your conclusions.

- Reviewer 1 reads `git diff main...fix-audit`: bugs the fixes add, each fix against its finding,
  every caller of each changed function, tests that cannot fail.
- Reviewer 2 builds the release, serves `dist`, and runs the merged-branch gates of section 5 in
  headless Chrome and Firefox, with the lanes' browser-check scripts. It reports each check as pass
  or fail, with what it saw. For the second half of the finding 13 gate it makes a throwaway
  worktree, puts the `panic!()` there, builds, runs the check and removes the worktree.

## 5. Gates

**Each lane, before it reports:**

- `cargo test` passes, with the new tests in it, and each new test was seen to fail before the fix.
- `cargo clippy --all-targets` shows no new warning. Some style warnings are there at `c05edc3`: list
  them before you start.
- `cargo build --release --target wasm32-unknown-unknown` shows no warning.
- Lane A, finding 11 only: run `cargo test gallery -- --ignored` before and after the change. The six
  files in `target/examples/` and the six `target/*.html` pages must be the same byte for byte.

**The merged branch, before the user is asked:**

- All of the above, once more.
- `NO_COLOR=true trunk build --release --public-url ./`, then the page opened in headless Chrome and
  in Firefox: the six examples open with no console error, an edit is saved to the address and
  survives a reload, Undo and Redo work, Save chart then Open… gives the same address, Export SVG
  and Export PNG give files.
- Every case of findings 2, 3, 4, 6, 7, 8 and 10, and the Test of finding 12, run in a real browser.
- The deploy check of finding 13 run by hand: serve `dist`, dump the page with the workflow's Chrome
  flags (`--headless=new --no-sandbox --virtual-time-budget=10000 --dump-dom`) on the Chrome
  installed here, and find the ready mark. Then the same on a build with a `panic!()` put after the
  first draw: the mark must be missing.

## 6. Decisions for the user

Ask these before the lane that needs them starts.

- **Finding 2:** how far to go. The full fix rewrites attachments when a unit is deleted or added,
  and ends an attachment whose unit was deleted, with a message. A smaller step only lists such a
  change under the chart. The nearest-unit rule itself is documented and stays.
- **Finding 1:** the fix changes two edge cases. A unit with a blank Strength, Equipment "3 Leman
  Russ", HQ personnel 10 and HQ equipment "1 Chimera" then counts 10 people and 3 Leman Russ (today:
  10 and 1 Chimera). A unit with Strength in words ("4 tanks") and HQ personnel 10 then counts as
  not known (today: 10).
- **Finding 5:** the shared limit also shortens honest rows. A chart with 200 formations lists 10
  kinds of equipment in each row of the key, then "and more".
- **Finding 10:** press Ctrl+Z in the chart on the live page with a Greek keyboard layout. If it
  undoes, the finding is void: drop it.
- **Finding 18:** the checksum needs the `wasm-bindgen` release file downloaded once.
- **Wording to confirm:** the new messages of findings 2, 3, 4 and 8, and the new texts of finding
  19. Each finding gives a proposal.
- **Finding 20:** removing `PONYTAIL.md`, the report of the audit before this one. Remove this file
  too when the work is done.
- **Not in this list, still open from the earlier audit by decision:** the licences of the three
  lettering fonts, `wasm-opt`, six small dedupes, and `improvement.md`.
- **Set aside:** writing each letter's outline once and reusing it (`<defs>` and `<use>`). It would
  shrink pictures about ten-fold, but it changes the output and the path readers in the tests.
  Finding 11 has the small step.

## 7. The twenty findings

Field names used below: Strength is `count`, HQ personnel `hqcount`, Equipment `wargear`, HQ
equipment `hqkit`, Identical units `stack`, Stack identical subordinates `stacksubs`, Collapse
`collapsed`, Levels shown `levels`, Attached to `attachedto`, Override `override`, the key
`legend=1`.

### Must fix

#### 1. A unit's strength is counted wrong in the totals above it (lane A)

- **Where:** `src/symbol.rs`, `holds` (L1916-1924), the `own` closure at L1918.
- **Problem:** for a unit with no subordinates, the HQ fields win over Strength and Equipment when
  they are filled in. The total above counts only the HQ figure. The symbol still shows the full
  strength, and nothing is listed under the chart.
- **Case:** "1st Bn" with a blank Strength. Under it "A Coy" (Strength 120, HQ personnel 10,
  Equipment "3 Leman Russ", HQ equipment "1 Chimera", no subordinates) and "B Coy" (Strength 120,
  Equipment "3 Leman Russ"). A Coy is drawn "120 PERS". 1st Bn is drawn "130 PERS" with "1 Chimera,
  3 Leman Russ". Expected: 240 and "6 Leman Russ". `checks` returns nothing. The same happens to a
  unit whose subordinates are all in support, detached, hostile or individuals, and on the
  deployment chart.
- **Fix:** one line, then the comment at L1914-1915, which states the old rule:
  `let own = |hq: &str, stated: &str| if led || get(stated).trim().is_empty() { get(hq) } else { get(stated) };`
- **Test:** add the case to `strength_adds_up_and_is_checked` (L3731). Add the two edge cases of
  section 6 and say in the test that they are meant. A unit with only HQ personnel filled in must
  still count it.
- **Proof:** run natively by the auditor and by a verifier. Fix tried by both: 240 and "6 Leman
  Russ", all tests pass. None of the six examples has such a unit.

### Should fix

#### 2. Deleting or adding a unit can move another unit's attachment (lane B2)

- **Where:** `src/main.rs`: the toolbar handler (L211-246), which has one path for all its buttons.
  Delete is `what == "cut"`, done by `symbol::edit` at L221. And `Page::add` (L1646-1675, the splice
  at L1667). Helpers: `symbol::hosts` (`src/symbol.rs` L1528), `symbol::addresses` (`src/symbol.rs`
  L1536), `Page::carry` (`src/main.rs` L972).
- **Problem:** "Attached to" names a unit by designation, and the nearest unit with that designation
  is used. Drag, Parent unit and renaming rewrite the text so the attachment stays on the same unit.
  Delete, Library > Add and Insert unit file… rewrite nothing, so the attachment lands on another
  unit of the same name. Nothing is listed, because exactly one unit still matches.
- **Case 1:** Div > 1st Regt > A Coy and Mortars (Attached to "A Coy"); Div > 2nd Regt > A Coy.
  Delete 1st Regt's A Coy. Mortars is now attached to 2nd Regt's A Coy. The deployment chart and the
  totals change with no message.
- **Case 2:** the Dwarf example. Miners and Gyrocopter Flight are attached to "Vanguard", which is
  Karak Kadrin's. Save that Vanguard to the library, select Karaz-a-Karak, and press Add on the
  library tile. Both are now attached to the copy.
- **Fix:** before the edit, read `symbol::hosts`. After it, shift those indices past the removed or
  inserted range, store them in `self.hosts` and call `self.carry()`, which writes each unit's full
  address ("Vanguard, Karak Kadrin"). Put the shift in a plain function, so a native test can reach
  it. Four things the checkers found: `carry` skips an empty address, so ending the attachment of a
  unit whose host was deleted needs a loop of a few lines; `carry` must run before `pick` (L242 in
  the handler, the loop at L1669-1671 in `add`), because `pick` clears `hosts` (L929); the removed
  range is `from..branch(&units, from)`, read before the edit; and where no full address tells the
  two units apart, `addresses` falls back to what `calls` gives, so the change still happens there.
  About 15 to 20 lines. When an attachment ends because its unit was deleted, say so with
  `Page::say`. Proposed wording: "Mortars is no longer attached: the unit it was attached to was
  deleted."
- **Test:** none exists yet. A native test in `src/symbol.rs` for both cases: read `hosts`; apply
  `edit(.., "cut")` or the splice; shift; write `addresses(&list, &shifted)` into `attachedto`. The
  `hosts` of the result must equal the shifted list, with no host where the host was deleted. The
  same test without the rewrite shows the host moving at `c05edc3`. Then the page steps in a
  browser.
- **Proof:** run natively by two agents and on the page in headless Chrome. The fix was not built.
  README L101 states the nearest-unit rule and L104 promises the rewrite for renaming and moving
  only, so this is "should", and the README line needs the two new cases (docs to change).

#### 3. One bad library file can wipe the saved library (lane B1)

- **Where:** `src/main.rs`, `shelve` L1740, the same line for drawings at L1523, and the import at
  L1699-1700.
- **Problem:** `JSON::stringify(..).unwrap_or_default()` gives an empty string when the conversion
  fails, and that empty string is stored over the library.
- **Case:** the library holds "Mine 1" and "Mine 2". Import library… with a file whose one unit is
  nested 2,000 levels deep through `subordinates`. Three tiles show, and Export library saves an
  empty file. Click Save to library: the stored library (`order-of-battle-units`) is now empty, with
  no message. Reload: no tiles. A unit nested 1,000 deep is handled.
- **Fix:** at L1740 and L1523, when the conversion fails, do not call `set_item`, and say so with
  `Page::say`. Proposed wording: "The library could not be saved. A unit in it is nested too
  deeply." Better still, at L1700 add `text.is_empty() ||` to the skip condition, so a file that
  cannot be written back is not taken into the library.
- **Test:** browser check of the case. This code cannot run natively.
- **Proof:** run once in headless Chrome (also at 5,000 deep). The cause was read in the code. The
  fix was not tried.

#### 4. A chart too big for a link is lost, or opens a blank page (lane B1)

- **Where:** `src/main.rs`, `Page::address` (L1890-1894) and `Page::link` (L1598-1609).
  `src/symbol.rs`: `pack` has no limit, `unpack` refuses more than `MAX_UNPACKED` (4 MB, L2936).
- **Problem:** nothing checks the size when a link is written. The page writes links it will refuse
  to open, and Chrome drops an address over 2 MB.
- **Case 1:** browser storage refuses writes (emulate with a `Storage.prototype.setItem` that
  throws). Open a 500-unit chart, Use an image… (about 15 KB) as the top unit's badge, click Apply
  to subordinates (`dress-under`). The address is written with no message. Reload: "This chart link
  is incomplete or damaged…" and one unit. Type one letter: the address is overwritten and the
  chart is gone. It starts at about 270 units with an image. 200 units reopen whole.
- **Case 2:** Open… a chart file whose one unit has 2.5 MB of random text in `notes`. Chrome goes to
  `about:blank#blocked`, a white page. 1.7 MB still opens.
- **Case 3:** Open… a file with a 1 MB name and a million "é" in `notes`. The page reloads to a blank
  chart with the "damaged link" message, which is wrong for a file.
- **Fix:** in `address`: stow first. If the stowed link is longer than `symbol::MAX_UNPACKED`, or
  `replace_state` fails (read its result in the same `if`; it is dropped today), do not write the
  address, and say: "This chart is too large for a link. Use Save chart to keep it." Run
  `self.keep()` in both cases, until finding 12 moves it. `walk` reaches `address` twice for each
  Undo (L1792 through `save`, and L1821), and `say` appends to the message already shown (L1414):
  make sure an Undo shows the sentence once. In `link`: return an error when the link is longer
  than `MAX_UNPACKED`, or the packed link is longer than 2,000,000 characters: "This chart file is
  too large to open." About six lines.
- **Test:** browser check of the three cases. Also try Firefox, which may have a shorter limit.
- **Proof:** case 1 run by two agents in headless Chrome, and the `address` half of the fix tried
  there (message shown, address unchanged, reload gives 500 units). Cases 2 and 3 run once. The
  `link` half was not tried.

#### 5. A small crafted link can freeze the page for 16 seconds (lane A)

- **Where:** `src/symbol.rs`: the equipment column of the key's strength table (L2457-2460), `listed`
  (L1849-1852), `MAX_KINDS` (L1827, 40).
- **Problem:** the limit of 40 kinds is for each row, not for the table. `key` also runs six times
  for each drawing.
- **Case:** a link with `legend=1` and 500 units, unit i one level below unit i-1, each with
  `wargear=3 Chimera i, 9 lasguns i` and `hqkit=1 Salamander i`. About 20,000 entries are drawn. In
  headless Chrome: 15.8 s to the first drawing, a 67.8 MB chart and an 84 MB Export SVG link. The
  packed link is 9,464 characters. Five chains of 100 units: 9.9 s and 54 MB. With the key off:
  1.6 s. A real regiment with 12 kinds is not affected.
- **Fix:** share one limit across the table. Each row lists at most `2000 / rows`, held between 1 and
  `MAX_KINDS`, then "and more". Give `listed` that number as a second argument (grep its other
  callers; they pass `MAX_KINDS`). About four lines.
- **Test:** extend `kinds_keep_to_their_limit` (L3713) with a chain of 500, and assert the chart is
  under 20 MB (12.9 MB with the fix, 67.6 MB without). The test today holds a chain of 50 under
  4 MB. Time the new case without optimisation. If it takes more than a few seconds, shorten the
  chain, scale the limit, and say so in the report.
- **Proof:** run natively by two agents and in headless Chrome by one. Fix tried: about 1 s and
  12.9 MB for the chain, 12.2 MB for the five chains, all tests pass.

#### 6. Move left and Move right break up a stack (lane B2)

- **Where:** `src/main.rs`: the toolbar handler L217-219, `beside` (L1172-1179), `idle` (L1183).
  `symbol::spots` (L2727) and `Page::drop_on` (L1135) are the path a drag uses.
- **Problem:** a stack is several identical units drawn as one symbol, and selecting it selects the
  first of them. The buttons swap that unit with the next unit inside the same stack.
- **Case:** Regt with Stack identical subordinates ticked; under it 1st, 2nd and 3rd Coy, identical,
  then Guns. Select the stack and press Move right three times. Presses 1 and 2 leave the picture
  the same. Press 3 moves 1st Coy alone past Guns and leaves "2nd–3rd Coy". Expected after one
  press: Guns, then the stack of three. README L23-25 says the buttons do the same as dragging.
- **Fix:** where the symbol that holds the selected unit stands for several units, do as `drop_on`
  does at L1141-1142, in two statements:
  `let spots = symbol::spots(&page.units.borrow(), &its_units, &neighbour_units, what);` and then
  `return page.assign(&spots);`. Do not hold a borrow of `page.units` across `assign`: it replaces
  the chart, and the page would panic. `what` ("left" or "right") can be passed as the side: `spots`
  reads "left" as before and anything else as after. `idle` must agree, so the button is dimmed
  when the stack has no neighbour. About ten lines. Where only the deployment chart is drawn, the
  old code stays: say so in the report.
- **Test:** a native test of `spots` and `reassign` on the case, beside
  `dragged_stacks_stay_in_their_formations` (L4025). The page steps in a browser.
- **Proof:** run natively by two agents and on the page in headless Chrome. Only the `spots` and
  `reassign` call of the fix was run: it gives Guns, 1st, 2nd, 3rd.

#### 7. After Undo, a different unit is selected (lane B2)

- **Where:** `src/main.rs`: `walk` L1815, `record` (L1775-1786), `able` (L1197, reads the length of
  the history), the chart's change handler (L257-263).
- **Problem:** `walk` keeps the selection by position: `self.at.get().min(units.len() - 1)`. After
  undoing an Add, a Duplicate or a move, that position holds another unit.
- **Case:** Regt > A > A1, and B. Select A, click Add subordinate, click Undo. B is now selected, and
  typing a designation renames B. Expected: A is selected.
- **Fix:** keep the selection beside each link in `past`. `record` stores `(link, self.at.get())`,
  the change handler writes the new selection into the current entry, and `walk` selects
  `links[to].1.min(len - 1)`.
- **Test:** the browser check of the case first: at `c05edc3`, B is selected after Undo. Then, when
  part d of finding 16 has moved `record` into a plain function, add to its test that each entry
  keeps the selection recorded with it, and that stepping back gives that selection.
- **Proof:** run on the page in headless Chrome. The fix was not built.

#### 8. A file with more than 500 units opens cut short, with no message (lane B1)

- **Where:** `src/main.rs`: `flatten` (L665-674, the cap at L670), `link` (L1598-1609), `add`
  (L1646-1653).
- **Problem:** Open… keeps the first 500 units and says nothing. Save chart then writes only those.
- **Case:** Open… `{"mode":"fantasy","unit":{"name":"Top","subordinates":[ 599 units ]}}`. 500
  symbols are drawn, the last is "Sub 499", and no message is shown.
- **Fix:** let `flatten` read one unit past the cap (`<=` for `<` at L670). In `link`, return an
  error when it read more than `MAX_UNITS`: "This chart has more than 500 units. A chart can hold
  500." Insert unit file… would then say "this would add 501" for any larger file: make `add` say
  "more than 500" there. About four lines.
- **Test:** browser check. Neither the README nor the Help names the cap of 500 (docs to change).
- **Proof:** run by two agents in headless Chrome. Fix tried: the message shows and the open chart
  stays.

#### 9. Names like Dvořák, Škoda and Łódź are drawn with a box (lane A)

- **Where:** `src/symbol.rs`: `PLAIN` (L28-31) and `letters` (L430-442).
- **Problem:** `PLAIN` lists only Western European accents, though the comment above it says accented
  Latin letters are written without their accents. Other accented letters, a typed combining accent,
  a soft hyphen and a zero-width space are each drawn as the "unknown" box, in every lettering.
- **Case:** a designation or commander "Dvořák", "Škoda", "Łódź", "Erdős" or "İstanbul" has 1, 1, 2,
  1 and 1 boxes. "Cafe" followed by U+0301 has one. "Khazâd-dûm" has none.
- **Fix:** add to the two rows of `PLAIN`: Ă Ą to A, Ć Č to C, Ď Đ to D, Ę Ě to E, Ğ to G, İ to I,
  Ł Ľ to L, Ń Ň to N, Ő to O, Ř to R, Ś Š Ş Ș to S, Ť Ț to T, Ů Ű to U, Ź Ż Ž to Z, the small forms,
  and the dotless ı to i. In `letters`, drop U+0300 to U+036F, U+00AD and U+200B to U+200D. Æ, Œ, ß,
  Þ and Ð stand for two letters or have no plain form: leave them.
- **Test:** beside the Khazâd-dûm assertion (near L3279): no glyph of these names equals `UNKNOWN`,
  in every lettering, and "Škoda" draws the same as "Skoda".
- **Proof:** run natively by two agents. Fix tried by the verifier: no boxes, all tests pass. The
  verifier found the Romanian Ș and Ț missing from the first list. They are in the list above.

#### 10. Ctrl+Z does nothing on a Greek or Cyrillic keyboard (lane B2)

- **Where:** `src/main.rs`, the key handler L334-338.
- **Problem:** it matches the typed letter ("z" or "y"). On a non-Latin layout the browser reports
  the local letter ("ζ") for the same key.
- **Case:** with a Greek layout, click a symbol in the chart and press Ctrl+Z. Nothing is undone.
  The Undo button works.
- **Fix:** also match the physical key when the letter is not ASCII:

  ```rust
  let back = match (key.key().to_lowercase().as_str(), key.code().as_str()) {
      ("z", _) => !key.shift_key(),
      ("y", _) => false,
      (k, "KeyZ") if !k.is_ascii() => !key.shift_key(),
      (k, "KeyY") if !k.is_ascii() => false,
      _ => return,
  };
  ```

- **Test:** browser check with a key event that carries key "ζ" and code "KeyZ".
- **Proof:** such an event does nothing at `c05edc3`, and the fix compiles. It was **not** run on a
  real Greek layout. See section 6.

#### 11. More than half of every redraw is spent writing numbers (lane A)

- **Where:** `src/symbol.rs`: `Canvas::place` (L637-655), the `write!` at L646, and `round` (L488).
- **Problem:** `place` moves each letter's outline by reading every coordinate as text and printing
  it again with the general number formatter. On the Grand Alliance example (55 units, a 4.9 MB
  picture, 99% of it letter outlines) one edit keeps the page busy about 433 ms on a fast desktop,
  240 ms of it here, and about 2 s on a slow device.
- **Fix:** print the coordinates with whole-number arithmetic. This writer gives the same text as
  `{}` does for `round(v)`:

  ```rust
  /// `round(v)` as `{}` writes it, without the formatter: a large chart writes a million of these.
  fn num(out: &mut String, v: f64) {
      let h = (v * 100.0).round();
      if !(h.abs() < 1e15) {
          let _ = write!(out, "{}", h / 100.0);
          return;
      }
      if h.is_sign_negative() {
          out.push('-');
      }
      let n = h.abs() as u64;
      let (mut int, frac) = (n / 100, n % 100);
      let mut digits = [0u8; 20];
      let mut at = digits.len();
      loop {
          at -= 1;
          digits[at] = b'0' + (int % 10) as u8;
          int /= 10;
          if int == 0 {
              break;
          }
      }
      out.extend(digits[at..].iter().map(|&b| b as char));
      if frac != 0 {
          out.push('.');
          out.push((b'0' + (frac / 10) as u8) as char);
          if frac % 10 != 0 {
              out.push((b'0' + (frac % 10) as u8) as char);
          }
      }
  }
  ```

  In `place`, the line `let _ = write!(out, "{}{},{} ", &tok[..1], round(x), round(y));` becomes:

  ```rust
  out.push_str(&tok[..1]);
  num(&mut out, x);
  out.push(',');
  num(&mut out, y);
  out.push(' ');
  ```

- **Test:** `num` against `format!("{}", round(v))` for many values: 0.0, -0.0, 0.004, -0.004, 0.005,
  -0.005, 99.995, 1e14, 1e16, NaN, both infinities, and a few hundred thousand made by a fixed
  sequence. Then the gallery gate of section 5.
- **Proof:** tried in a scratch copy with two million values. All tests pass, all 12 gallery files
  are the same byte for byte, and the redraw of Grand Alliance in Chrome drops from about 340 ms to
  about 250 ms. The wasm file grows by 1 KB. Changing `opt-level` does not help: "z" 310-359 ms, "s"
  262-320 ms, 3 305-323 ms.

#### 12. Every save rebuilds three download files nobody asked for (lane B1)

- **Where:** `src/main.rs`: `keep` (L1318-1328), `address` (L1893 calls it), the click handlers at
  L198-203, the Save unit as file handler at L343, `walk` (L1792 and L1821).
- **Problem:** `keep` builds the Export SVG, Save chart and Save unit as file links 300 ms after each
  change. That is most of the save: about 63 of 66 ms on Grand Alliance, and 132 of 144 ms at 500
  units. The click handlers already rebuild the files before a download. `walk` runs it twice for
  each Undo.
- **Fix:** take `self.keep()` out of `address`. In the three click handlers call `page.keep()` after
  `page.save()`, and register the same handler for `contextmenu`, so "Save link as" gets a fresh
  file. Give Save unit as file (`unit-json`, L343) the `contextmenu` handler too. Keep the one
  `keep()` at load (L152). Do this after finding 4, which edits the same function. Export PNG reads
  the picture from the Export SVG link (`paint`, L1851), so the `chart-png` handler at L198-203 must
  run `keep` before the `paint` handler registered after it at L204-206.
- **Test:** browser check: after an edit, a click and a right-click on each of the three links give a
  file with the edit in it, and Export PNG gives a picture with the edit in it.
- **Proof:** measured by two agents. Fix tried in headless Chrome: an Undo click on Grand Alliance
  drops from 482 to 355 ms, and a click still gets a fresh file. With `offer_unit()` taken out of
  `keep` and no `contextmenu` handler, a right-click on Save unit as file gave the unit as it was
  at page load: that is why the handler is needed there.

#### 13. The deploy check passes on a page that dies after the first draw (lanes B2 and C)

- **Where:** `.github/workflows/pages.yml` L29-35, and the end of `main()` in `src/main.rs`.
- **Problem:** the check looks for `name="unit"`, which the first draw writes. A panic in the set-up
  after it leaves that text in the page, so a dead page is published.
- **Case:** put `panic!()` after the first `PAGE.with` block of `main()`, build, and run the
  workflow's Chrome command. Chrome logs `RuntimeError: unreachable`, and the dump still holds
  `name="unit"`.
- **Fix:** as the last line of `main()`:
  `PAGE.with(|page| page.doc.body().unwrap().set_attribute("data-ready", "").unwrap());`
  and in the workflow `grep -q 'data-ready' page.html`. Optional: replace `sleep 1` with
  `curl --retry 5 --retry-connrefused -sSf -o /dev/null http://localhost:8000/`. Nothing shows the
  one second was ever too short.
- **Test:** lane B2 runs the gate of section 5 on a build of its branch, healthy and panicking, with
  the new `grep`. Lane C only changes the step. The orchestrator runs the gate again once both
  halves are merged.
- **Proof:** run by a verifier. The healthy build has the mark, the dying build does not. A missing
  element id is already caught before the build by `every_hook_is_on_the_page` (`src/presets.rs`
  L287). What the check misses is a panic that native tests cannot reach.

#### 14. The examples test misses wrong totals in hidden units (lane C)

- **Where:** `src/presets.rs`, `examples_open_whole` (L238), the `checks` call at L258.
- **Problem:** the test runs `checks` on the list after `arrange` has removed collapsed and hidden
  units. The page runs it on the whole chart (`src/main.rs` L999).
- **Case:** in `presets/cadian-731st-infantry-regiment.json` add `"count": "999"` to the 1st
  Battalion (it states none; its HQ and companies total 567). The test fails, as it should. Now add
  `"collapsed": true` to the top unit, or `"levels": 1` to the look: the test passes. The page
  would show "1 issue to check".
- **Fix:** run `checks` once on the whole opened list, outside the `look` closure. The line count
  stays the same, and each message is then reported once, not twice.
- **Test:** the two variants above must fail. Put the file back afterwards
  (`git checkout -- presets/`): the changed example is never committed.
- **Proof:** run by two agents. Fix tried: both variants fail with the message, the stock suite
  passes.

#### 15. What a new unit inherits is decided in untested code (lane B2)

- **Where:** `src/main.rs`: the toolbar handler L222-241, `without` (L659-661), `called` (L583-595).
- **Problem:** Add subordinate, Add sibling and Add individual copy the selected unit and strip some
  fields. That runs only in the browser.
- **Case:** remove "stack" from the list at L233. A new subordinate of a unit with Identical units 3
  is then three units too, and the totals above count it nine times: Div > Bn (stack 3) > Coy
  (count 10, stack 3) gives 90 PERS, not 30. Every test still passes.
- **Fix:** move L222-241 into one plain function beside `without`, for example
  `fn fresh(fields: &str, what: &str) -> String`. Clearing the parent's `collapsed` (L234) stays in
  the handler.
- **Test:** in the test module of `src/main.rs`: `fresh` on a unit with every stripped field set, for
  "add", "sibling" and "individual"; and
  `without("name=A&stack=3&stacksubs=1&override=1", &["stack", "override"]) == "name=A&stacksubs=1"`.
  Optional: `called` for a designation equal to its unit type, which is said once.
- **Proof:** the mutation was run by two agents and all tests passed. `fresh` with its test was
  tried by a verifier: it fails when "stack" is dropped.

#### 16. Four rules have no test that fails when they break (lanes A and B2)

Each rule was broken on purpose in a scratch copy, and all 41 tests still passed.

- **a. The (-) mark, lane A.** `shown` (`src/symbol.rs` L1964). Change `rel.contains(&3)` to
  `rel.contains(&2)` and the suite passes. Test: three formations, each with one subordinate. With
  the subordinate in support the mark from `shown` is "", detached "reduced", attached "reinforced".
  (One formation with all three gives "both".) Tried.
- **b. Override with a blank Strength, lane A.** `Tally::stated` (L1892-1896). Replace the condition
  at L1894 with `true` and the suite passes. Test, in
  `a_total_that_differs_is_flagged_until_it_is_overridden` (L4971): Regiment > Battalion (Override,
  Equipment "9 Leman Russ", HQ personnel 20, blank Strength) > Rifles (Strength 100, "3 Leman
  Russ"). The regiment counts 120 people and "9 Leman Russ". Tried.
- **c. A key wider than the chart, lane A.** `chart` at L2630: replace `x0.min(kx)` with `x0` and the
  suite passes, while a one-unit chart with the key on has 451 points of the key outside the
  picture. Test, in `long_stack_wraps_and_key_stands_clear` (L4158): run the block from
  `let at = keyed.match_indices(...)` to the end of the loop that asserts "is outside the picture"
  and "of the key lies on a mark" (L4174-4187) a second time for `&tree[..1]` with `legend=1`. Find
  the key group by that chart's number of boxes, and keep the two assertions above the block
  (L4172-4173) out of the second run. Tried.
- **d. The Undo history, lane B2.** `record` (`src/main.rs` L1775-1786). Remove
  `links.truncate(*at + 1);` and raise the cap, and the suite passes. Fix: move the body into a
  plain function over the history, so the method is one call. Test: record a, b, c; step back one;
  record d; expect a, b, d at index 2. Then record 60 and expect 51 kept. Do this after finding 7,
  which changes what the history holds. Not written yet.

#### 17. A collapsed formation can drop out of the key's strength table (lane A)

- **Where:** `src/symbol.rs`, `fold`: what makes units identical (the tuple `this`, L1593), and
  L1637-1639.
- **Problem:** units are stacked when they are drawn the same. A formation whose subordinates are
  hidden is drawn like a unit with none. The stack takes `leads` from the first of them only.
- **Case:** "Bn" with Stack identical subordinates ticked. Under it "1st Coy" (Strength 40, no
  subordinates) and "2nd Coy" (HQ personnel 10, Collapse ticked) with "P" (Strength 30) under it.
  They are drawn as one symbol, "1st–2nd Coy, 2 × 40 PERS", and 2nd Coy has no row in the key's
  strength table. README L126-127 says a collapsed formation stays there. In the other order the
  row is there and its HQ column reads 50. The same happens with Levels shown = 2.
- **Fix:** add `leads(units, i)` to the tuple `this`. One line.
- **Test:** add the case to `identical_units_stack_and_units_collapse` (L4748). Two collapsed
  formations that are alike must still stack.
- **Proof:** run natively by two agents. Fix tried: the two are drawn apart, all tests pass.

### Nice to have

#### 18. The build still runs one unchecked download (lane C)

- **Where:** `.github/workflows/pages.yml` L23-28.
- **Problem:** the workflow checks Trunk's download against a SHA-256. Trunk 0.22.2 then downloads
  the `wasm-bindgen` tool during the build and does not check it.
- **Fix:** in the install step, download the `wasm-bindgen` release for x86_64 Linux in the version
  `Cargo.lock` names (0.2.130), check it with `sha256sum -c` against a checksum written in the
  workflow, and unpack `wasm-bindgen` into `$HOME/.cargo/bin`. Trunk uses a `wasm-bindgen` on the
  path when the version matches, and then downloads nothing. The archive is thought to hold a top
  folder, so `tar` needs `--strip-components=1`: check this. Add a comment that the checksum changes
  with the version in `Cargo.lock`.
- **Test:** before the push, `sha256sum -c` passes on the downloaded file, and `tar -tzf` shows
  where `wasm-bindgen` lies in the archive, which settles `--strip-components`. After the push
  (step 7 of the plan), the build log on GitHub shows no `wasm-bindgen` download.
- **Proof:** read only. Trunk's `src/tools.rs` at tag v0.22.2 has no checksum code. Nothing was
  downloaded or run. See section 6.

#### 19. A few texts no longer match the app (lanes C and B2, and the orchestrator)

- `index.html` L7 and L12 (lane C): the search description and the link-preview description name
  only the Imperial Guard. The mode also covers the Space Marines. Proposed: L7 "Draw
  order-of-battle charts for fantasy armies or for the Imperial Guard and the Space Marines of
  Warhammer 40,000, and export them as SVG or PNG." L12 "Draw order-of-battle charts for fantasy
  armies or the Imperial Guard and the Space Marines, and export them as SVG or PNG."
- `src/main.rs` L856 (lane B2): the page title in that mode, "Order of Battle: Imperial Guard
  charts", and the comment at L852 that says the same. Proposed: "Order of Battle: Warhammer 40,000
  charts".
- `README.md` L14 (orchestrator): names a "field manual" theme. The seven Military themes are NATO
  full colour, NATO black and white, chinagraph overlay, 1940s typescript, staff blueprint,
  Eastern-bloc map and night map red lens.
- `README.md` L158 (orchestrator): "Export a chart to see their names and values". Export gives an
  SVG or a PNG. The file with the field names comes from Save chart.
- Optional: old button names in code comments (`src/main.rs` L114, L342, L364, L462, L488, L1566,
  L1683, lane B2; `src/presets.rs` L1-2 and L346, lane C). At `src/symbol.rs` L81-84 (lane B2) the
  doc comment of `HIDDEN` (L81) stands above `STILL`: move it down to L84.

#### 20. Small leftovers (lanes C and B2)

- `Cargo.toml` L28 (lane C): the `web-sys` feature `HtmlFormControlsCollection` is used nowhere. The
  release build passes without the line. Run by two agents.
- `src/main.rs` (lane B2): the same four lines, `pick`, `draw`, `show(None)`, `later`, stand at
  L242-245, L297-300, L1154-1157 and L1239-1242. One method `fn changed(&self, at: usize)` replaces
  them. The end of `add` (L1672-1674) differs: leave it.
- `PONYTAIL.md` (lane C): the report of the earlier audit. Nothing refers to it and its findings are
  done. `git rm` on the user's yes.

## 8. Ten smaller findings (second pass)

Ask the user before starting these. Lane A takes the `src/symbol.rs` ones, lane B the `src/main.rs`
ones, lane C the one in `src/presets.rs`.

- **S1. The library reads as full in one mode when the other mode's units fill it.** `src/main.rs`
  L346 and L1724. Save to library is refused, and the message tells the user to delete a tile that
  this mode does not show. Fix: reword both messages: the library holds 100 units across both modes.
  Run once in Chrome.
- **S2. An edit in the last 300 ms before following a link is missing after Back.** `src/main.rs`
  L1872-1875; `index.html` L24, L33-34, L55. The example links, the mode links and New chart
  navigate at once, before the pending save runs. Fix: one click listener on the document. When the
  target is inside `#examples a, .modes a, #reset`, clear the timer and call `save()`. About seven
  lines. Run by two agents; fix tried.
- **S3. Keyboard focus is lost when the chart is redrawn.** `src/main.rs`, `chart` (L989-1021),
  L1062, L1019. Ctrl+Z pressed in the chart, or Override pressed with the keyboard, leaves the focus
  on the page body. Fix: before the rebuild, note whether the focus is inside a chart or the list of
  issues. After it, focus that chart's selected symbol. Remember which chart when both are shown.
  Run in Chrome; fix not built.
- **S4. A move that turns a unit into an individual drops the attachments to it.** `src/symbol.rs`,
  `reassign` L2768-2772. `reassign` promises to refuse such a move. Fix: in that loop, before the
  check at L2770, return an error when `embedded(&list, host)`. The message at L2771 is about two
  units with one designation, so this needs a message of its kind that also starts "Not moved.",
  with the names from `who`. Found by a fuzz run at four seeds; not verified by a second agent.
- **S5. On the deployment chart, a shared attachment is marked "?" only when it does not divide
  evenly.** `src/symbol.rs`, `deploy` L1750-1752. The code at L1752 marks the share only when the
  personnel do not divide evenly. The comment at L1750 calls every such share an estimate. No total
  is wrong. Leave it unless the user wants the mark in both cases. The fix that was tried covers
  one case of two.
- **S6. The Attached to suggestions miss two designations that differ only in the case of
  non-English letters ("Λόχος", "ΛΌΧΟΣ").** `src/symbol.rs`, `calls` L1492 against `designations`
  L1501. The list offers both without their parent units. Fix: use the matcher's list,
  `let lower = designations(units);`, and compare `lower[i]`. Do not lowercase inside the loop: that
  took 28 ms a call at 500 units. Run by two agents; fix tried.
- **S7. A livery with no second colour hides half the icon on unfilled marks.** `src/symbol.rs` L930
  and L2117. Only a hand-written file or link reaches it. Fix: one helper for the two fallbacks. It
  makes the icon visible but still faint in half the cases, so leaving this alone can be defended.
- **S8. With a full library, every key typed in a chart-settings field redraws all library tiles.**
  `src/main.rs` L183-189. 45 ms a key with 100 units in the library. Fix: move `page.shelve(false)`
  to a handler of the form's `change` event. Fix tried: 1 ms a key.
- **S9. One image on all 500 units makes each save take about a second.** `src/main.rs` L1546-1557;
  `src/symbol.rs`, `stow` L2902-2912. Mostly finding 12. Then remember results in `symbol::stow` by
  the raw field value, about six lines (lane A, after finding 12 is merged). The rest is the
  decision noted at `src/main.rs` L1546.
- **S10. The examples test reads a unit without the starting values of the form's colour fields.**
  `src/presets.rs`, `fields` (L148-189; the loop for the form's starting values is L181-186). An
  example that sets Custom without a colour passes the
  test and is flagged on the page. Fix: insert the `value` of every colour or number input the unit
  does not name. Four lines. Run by two agents; fix tried.

## 9. Dropped as false: do not fix

Two of the 40 findings were false:

- **A link with `alike=2` kills the page.** False. A native test copied `src/main.rs` L1036 and
  missed that every unit passes through the form at load (section 3). Checked in headless Chrome on
  the release build: `#name=A&sub=1&name=B&alike=2` draws two symbols, the page stays alive, and the
  console is clean.
- **A `units=` field in a link overflows the count in the chart's title.** False for the same
  reason. `describe_chart` (`src/symbol.rs` L1301) does sum with a plain `.sum()`, and
  `.fold(0, usize::saturating_add)` would harden it, but no input reaches it today.

Two more ideas were tested during the audit and dropped before they became findings:

- **Export SVG stops working on large charts.** False. Chrome and Firefox both start the download at
  every size up to the cap: 495 symbols, a 32.5 MB picture, a 42 MB link. Chrome takes 1 to 6 s to
  start it.
- **The slow redraw comes from `opt-level = "z"`.** False. See finding 11.

## 10. Checked and found sound: do not audit again

- No way was found to inject markup: every text that reaches the page or a picture goes through
  `esc`, a checked colour (`hex`), a checked image (`picture`) or a number.
- Damaged and hostile links, files, images and stored values (44 addresses, 23 files, 15 images, 27
  shapes of stored data) open a chart or show a message. No panic was found on any input path.
- 8,500 random charts and 4,000 random sequences of moves ran with no panic. Every unit was kept,
  and the totals of the administrative and the deployment chart agreed.
- All sums and products in the totals saturate. Stacks of 2 to 4 multiply strength, equipment and HQ
  everywhere.
- A picture cannot be replaced by another with the same digest: `stow` compares, and `unstow` checks
  the digest again.
- No `RefCell` is borrowed twice across a handler.
- All six examples: a reload gives the same address and the same picture byte for byte; Save chart
  then Open… gives the same address; the exported SVG parses; Export PNG gives a PNG.
- Undo and Redo restore the right charts. Every edit path ends in a save. Typing followed at once by
  another action keeps the last key, except for the case of S2.
- The numbers in the README match the tables in the code. The build on GitHub uses the versions
  `Cargo.lock` names.
- A mutation run of 52 broken rules: the tests caught 42. The rest are in findings 14 to 16.

## 11. Not checked

- Safari, real phones and touch. Firefox was used only for the export test.
- Keyboard and screen-reader use, beyond S3.
- Finding 10 on a real Greek layout. Finding 13 and finding 18 on GitHub's build machine.
- Drag and drop driven in a browser: the move rules were run natively.
- The artwork tables (`src/art.rs`, `src/imperial.rs`, `src/typefaces.rs`) and `style.css`, beyond
  scripted scans.
- Near-copies between the administrative and the deployment code in `src/symbol.rs`.
- Two tabs writing the library at once.
- Whether connecting lines cross each other, and whether the key can lie over one.
- A browser store that is really full. A `setItem` that throws was used in its place.

## 12. Progress

The orchestrator fills this in. States: open, in work, merged, dropped.

| # | Finding | Lane | State |
| --- | --- | --- | --- |
| 1 | Strength counted wrong in the totals above | A | merged |
| 2 | Delete or add moves an attachment | B2 | merged; in full, as decided |
| 3 | A bad library file wipes the library | B1 | merged |
| 4 | A chart too big for a link | B1 | merged |
| 5 | A crafted link freezes the page | A | merged |
| 6 | Move left and right break up a stack | B2 | merged |
| 7 | Undo selects a different unit | B2 | merged |
| 8 | A file over 500 units is cut short | B1 | merged |
| 9 | Central European letters drawn as a box | A | merged |
| 10 | Ctrl+Z on a Greek or Cyrillic layout | B2 | merged; it matches the code of the key, not its place |
| 11 | Redraw spends half its time writing numbers | A | merged |
| 12 | Every save rebuilds three downloads | B1 | merged |
| 13 | The deploy check passes on a dead page | B2, C | merged |
| 14 | The examples test misses hidden units | C | merged |
| 15 | New-unit inheritance is untested | B2 | merged |
| 16 | Four rules with no failing test | A, B2 | merged |
| 17 | A collapsed formation drops out of the key | A | merged |
| 18 | One unchecked download in the build | C | merged |
| 19 | Texts that no longer match the app | C, B2 | merged |
| 20 | Small leftovers | C, B2 | merged; this file goes with it |
| S1-S4, S6, S8-S10 | Eight of the ten smaller findings | A, B1, B2, C | merged |
| S5, S7 | The other two | none | dropped, as decided |
