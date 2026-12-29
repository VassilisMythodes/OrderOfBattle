//! The Family tree tab: draws one person and a tree of persons, and checks the tree. String work as in `symbol`, from the
//! parts that a unit symbol is drawn from, so `cargo test` checks it natively.
//!
//! A tree is the list a unit chart keeps: each person as a depth and the form's fields, ahead of those under them. Who
//! belongs to whom is the order of that list and the `tie` of each person, and nothing else.

use crate::art::{self, Art, Frame};
use crate::imperial::{self, Style};
use crate::packs::{pack, Pack, PACKS};
use crate::symbol::{broken, contrast, crowded, dashes, decorate, document, draws, esc, grid, hand, hex, instead, kit, knob, layout, named, neighbour, over, picture, place, points, round, scale, sizename, span, style, tips, under, wire, Canvas, Item, Spot, Unit, DROP, MAX_LABEL, MAX_TEXT, OWN, ROW, WRAP};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;

/// (id, the pattern of `symbol::wire` that its line is drawn in, whether the person is drawn beside the one above and not
/// below). The first is what a person starts as: their field is then blank.
pub const TIES: &[(&str, &str, bool)] = &[
    ("child", "solid", false),
    ("adopted", "dashed", false),
    ("natural", "dotted", false),
    ("sworn", "chain", false),
    ("successor", "barbed", false),
    ("spouse", "double", true),
    ("consort", "dashed", true),
];

/// The marks above a frame, by their ids: a crown, the label of three points that an heir's arms bear, and an hourglass, as
/// a regent rules for a time.
pub const RANKS: &[&str] = &["head", "heir", "regent"];

/// How `RANKS` are drawn, each round its middle, 13 up and down from it at most: told apart by shape alone, and at half size.
const MARKS: [&str; 3] = [
    "M-15,13 L-20,-8 L-9,1 L0,-13 L9,1 L20,-8 L15,13 Z",
    "M-20,-9 L20,-9 L20,-2 L18,-2 L20,11 L10,11 L12,-2 L3,-2 L5,11 L-5,11 L-3,-2 L-12,-2 L-10,11 L-20,11 L-18,-2 L-20,-2 Z",
    "M-12,-13 L12,-13 L12,-9 L2,0 L12,9 L12,13 L-12,13 L-12,9 L-2,0 L-12,-9 Z",
];

/// (id, label). The page lists the first, living, itself, with no id.
pub const STATUSES: &[(&str, &str)] = &[("deceased", "Deceased"), ("exiled", "Disowned or exiled"), ("uncertain", "Uncertain or legendary")];

/// What the children of a person, or of every person on the tree, stand in: the ids are the unit chart's.
const WAYS: [(&str, &str); 2] = [("horizontal", "Side by side"), ("vertical", "In a column")];

/// The preset of a tree, or the first if its mode names none.
fn preset(mode: &str) -> &'static Pack {
    pack(mode).unwrap_or(&PACKS[0])
}

/// Every pick-one field of the tree's two forms with its options, as `symbol::choices` gives a unit's.
pub fn choices(mode: &str) -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    let (pack, kit) = (preset(mode), kit(mode));
    vec![
        ("folk", pack.frames.to_vec()),
        ("icon", pack.icons.to_vec()),
        ("status", STATUSES.to_vec()),
        ("rank", pack.ranks.to_vec()),
        ("tie", pack.ties.iter().map(|t| (if t.0 == TIES[0].0 { "" } else { t.0 }, t.1)).collect()),
        ("fill", vec![("custom", "Custom colour")]),
        ("layout", WAYS.to_vec()),
        ("style", kit.looks.iter().map(|s| (s.id, s.label)).collect()),
        ("flow", WAYS[1..].to_vec()),
        ("lettering", kit.letterings.to_vec()),
        ("crest", kit.crests.iter().map(|c| (c.0, c.1)).collect()),
    ]
}

/// The frame that a preset offers under this id, or its first. An id is looked up in the tables of the tab that the preset
/// draws with, then among the plain shapes, then in the other tab's.
fn frame(mode: &str, id: &str) -> &'static Frame {
    let pack = preset(mode);
    let id = pack.frames.iter().find(|f| f.0 == id).unwrap_or(&pack.frames[0]).0;
    let other = if pack.base == "40k" { art::FRAMES } else { imperial::SERVICES };
    let tables = [kit(mode).frames, imperial::APP6, other];
    tables.into_iter().flatten().find(|f| f.id == id).unwrap_or(&kit(mode).frames[0])
}

/// The icon that a preset offers under this id, if it does: looked up as a frame is.
fn icon(mode: &str, id: &str) -> Option<&'static Art> {
    let pack = preset(mode);
    pack.icons.iter().find(|i| i.0 == id)?;
    let other = if pack.base == "40k" { art::ICONS } else { imperial::ICONS };
    kit(mode).icons.iter().chain(other).find(|a| a.id == id)
}

/// Which of `TIES` joins a person to the one above.
fn tie(get: &dyn Fn(&str) -> String) -> usize {
    let id = get("tie");
    TIES.iter().position(|t| t.0 == id).unwrap_or(0)
}

/// Who each person is under, and whether each is drawn beside that person: read in one pass, as `symbol::over` goes through
/// the list anew for every person. A partner has no partners, and one at the top of the tree has nobody to stand beside.
fn family(units: &[Unit]) -> (Vec<Option<usize>>, Vec<bool>) {
    let (mut up, mut beside, mut line) = (vec![], Vec::<bool>::new(), Vec::<usize>::new());
    for (i, unit) in units.iter().enumerate() {
        while line.last().is_some_and(|&p| units[p].0 >= unit.0) {
            line.pop();
        }
        let p = line.last().copied();
        let joined = p.is_some_and(|p| !beside[p]) && TIES[tie(unit.1)].2;
        up.push(p);
        beside.push(joined);
        line.push(i);
    }
    (up, beside)
}

/// Whether person `i` is drawn beside the person above.
pub fn partner(units: &[Unit], i: usize) -> bool {
    family(&units[..=i]).1[i]
}

/// Where person `at` goes to move `left` on the tree, or else right, as `symbol::spots`, if they can: past the next child
/// there, and a partner past the next partner. Partners stand by turns on the right and the left of the person, the first
/// of them on the right, so the one drawn next is mostly the last but one or the next but one of the list.
pub fn sideways(units: &[Unit], at: usize, left: bool) -> Option<Vec<(usize, Spot)>> {
    let beside = family(units).1;
    if !beside[at] {
        return neighbour(units, at, left, |j| beside[j]).map(|j| vec![(at, if left { Spot::Before(j) } else { Spot::After(j) })]);
    }
    let all: Vec<usize> = under(units, over(units, at)?).filter(|&i| beside[i]).collect();
    let n = all.iter().position(|&i| i == at)?;
    let to = if (n % 2 == 1) == left { n + 2 } else if n < 2 { 1 - n } else { n - 2 };
    let (first, last) = (n.min(to), n.max(to));
    Some(vec![(*all.get(last)?, Spot::Before(all[first])), (all[first], Spot::After(all[last - 1]))])
}

/// A field as words on one line, shortened to a line's worth of letters, or none if it is blank.
fn brief(get: &dyn Fn(&str) -> String, key: &str) -> Option<String> {
    let text = get(key).chars().take(MAX_LABEL).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
    let short = || text.chars().take(MAX_TEXT - 1).collect::<String>().trim_end().to_string() + "\u{2026}";
    Some(if text.chars().count() > MAX_TEXT { short() } else { text }).filter(|t| !t.is_empty())
}

/// What the page calls a person: by name, or by title.
pub fn called(get: &dyn Fn(&str) -> String) -> String {
    brief(get, "name").or_else(|| brief(get, "role")).unwrap_or_else(|| "Unnamed person".into())
}

/// What a tie or a mark is called, if `list` has it: as Names in the key has it, else as the preset does.
fn term(get: &dyn Fn(&str) -> String, list: &[(&str, &str)], id: &str) -> Option<String> {
    let own = list.iter().find(|t| t.0 == id)?.1;
    Some(sizename(&|_: &str| get("keynames"), id).unwrap_or_else(|| own.into()))
}

/// A person in words: the labels, the icon, the status, the mark and the group that their card shows, for the title of their
/// picture and for a screen reader.
pub fn describe(get: &dyn Fn(&str) -> String) -> String {
    let pack = preset(&get("mode"));
    let group = pack.words.iter().find(|w| w.0 == "word-group").map_or("House or clan", |w| w.1);
    let status = STATUSES.iter().find(|s| s.0 == get("status")).map(|s| s.1.to_string());
    let role = brief(get, "name").and_then(|_| brief(get, "role"));
    let icon = if draws(&get("emblem")) { named(get, "emblemname") } else { pack.icons.iter().find(|i| i.0 == get("icon")).map(|i| i.1.to_string()) };
    let group = brief(get, "group").map(|g| format!("{group}: {g}"));
    let parts = [role, brief(get, "dates"), icon, status, term(get, pack.ranks, &get("rank")), group, brief(get, "notes")];
    std::iter::once(called(get)).chain(parts.into_iter().flatten()).collect::<Vec<_>>().join(", ")
}

/// What the target of person `i` says after that: "generation 3", "partner of Aldo".
pub fn seat(units: &[Unit], i: usize) -> String {
    let (up, beside) = family(&units[..=i]);
    match up[i] {
        Some(p) if beside[i] => format!("partner of {}", called(units[p].1)),
        _ => format!("generation {}", std::iter::successors(Some(i), |&p| up[p]).filter(|&p| !beside[p]).count()),
    }
}

/// The tree in words: the title of its picture and the name of its files. A symbol that stands for hidden persons too counts
/// them all.
pub fn describe_chart(units: &[Unit]) -> String {
    let name = brief(units[0].1, "title").unwrap_or_else(|| called(units[0].1));
    let n: usize = units.iter().map(|u| u.1("units").parse().unwrap_or(1)).sum();
    format!("{name}: family tree, {n} {}", if n == 1 { "person" } else { "persons" })
}

/// A group: its name as the list first has it, the persons in it, the custom colours that they give, each once, and the
/// colour it is drawn in.
struct Group {
    name: String,
    who: Vec<usize>,
    own: Vec<String>,
    colour: String,
}

/// The custom colour of a person, if they have one.
fn custom(get: &dyn Fn(&str) -> String) -> Option<String> {
    Some(get("colour").to_lowercase()).filter(|c| get("fill") == "custom" && hex(c).is_some())
}

/// The groups of a tree, in the order the list first names them, whatever the capitals of a name. A group has the first
/// custom colour that a person in it gives, else the next of the look's: its four tones in the light shade, then the medium,
/// then the dark, each once and none that is the paper's, and from the first again after the last. A look that draws
/// outlines only has the dark shade, then the medium: an outline in the light one cannot be seen on its paper.
fn houses(units: &[Unit]) -> Vec<Group> {
    let look = style(units[0].1);
    let mut tones: Vec<&str> = vec![];
    for &shade in if look.outline { &[2, 1][..] } else { &[0, 1, 2] } {
        for tone in look.tones {
            if tone[shade] != look.paper && !tones.contains(&tone[shade]) {
                tones.push(tone[shade]);
            }
        }
    }
    let (mut known, mut groups) = (HashMap::new(), Vec::<Group>::new());
    for (i, unit) in units.iter().enumerate() {
        let Some(name) = named(unit.1, "group") else { continue };
        let n = *known.entry(name.to_lowercase()).or_insert(groups.len());
        if n == groups.len() {
            let colour = tones.get(n % tones.len().max(1)).unwrap_or(&look.ink).to_string();
            groups.push(Group { name, who: vec![], own: vec![], colour });
        }
        let group = &mut groups[n];
        group.who.push(i);
        group.own.extend(custom(unit.1).filter(|c| !group.own.contains(c)));
    }
    for group in &mut groups {
        group.colour = group.own.first().unwrap_or(&group.colour).clone();
    }
    groups
}

/// The groups whose colour is seen on the tree, each with those who show it: nobody whose symbol an image replaces.
fn showing(units: &[Unit]) -> Vec<Group> {
    let mut groups = houses(units);
    groups.iter_mut().for_each(|g| g.who.retain(|&i| instead(units[i].1).is_none()));
    groups.retain(|g| !g.who.is_empty());
    groups
}

/// The fill and the ink of a frame in this colour, or in none. A look that draws outlines only draws them in the colour.
fn dye(look: &Style, colour: Option<&str>) -> (String, String) {
    match colour {
        Some(colour) if look.outline => ("none".into(), colour.into()),
        _ => (colour.unwrap_or("none").into(), look.ink.into()),
    }
}

/// The colour of every person: that of their group, or with no group a custom one or none.
fn coloured(units: &[Unit]) -> Vec<Option<String>> {
    let mut colours: Vec<Option<String>> = units.iter().map(|u| custom(u.1)).collect();
    for group in houses(units) {
        group.who.iter().for_each(|&i| colours[i] = Some(group.colour.clone()));
    }
    colours
}

/// The fill and the ink of every person's frame.
fn dyed(units: &[Unit]) -> Vec<(String, String)> {
    let look = style(units[0].1);
    coloured(units).iter().map(|c| dye(look, c.as_deref())).collect()
}

/// The colour of an icon on this fill: on one too dark or too light for the ink, that of the paper if it shows better.
fn inked<'a>(look: &Style, fill: &str, ink: &'a str) -> &'a str {
    if fill != "none" && contrast(ink, fill) < contrast(look.paper, fill).min(3.0) { look.paper } else { ink }
}

/// The fields written under a frame, each with the height of its capitals.
const LABELS: [(&str, f64); 4] = [("name", 16.0), ("role", 12.0), ("dates", 12.0), ("notes", 12.0)];

/// A person as drawn: the drawing, its box as left, top, width and height, where the frame ends to the left and to the right
/// at the height of `TIE`, and where the lines to children start, under the labels.
struct Card {
    out: String,
    area: [f64; 4],
    sides: (f64, f64),
    foot: f64,
}

/// How far down a card the lines to partners run: the middle of every frame, or near it.
const TIE: f64 = 100.0;

/// Draws a person with this fill and ink, each label cut to `most` letters.
fn draw(get: &dyn Fn(&str) -> String, (fill, ink): &(String, String), most: usize) -> Card {
    if let Some((out, [x0, y0, x1, y1])) = instead(get) {
        return Card { out, area: [x0 - 4.0, y0 - 4.0, x1 - x0 + 8.0, y1 - y0 + 8.0], sides: (x0, x1), foot: y1 };
    }
    let (mode, status, rank, look) = (get("mode"), get("status"), get("rank"), style(get));
    let frame = frame(&mode, &get("folk"));
    let pts = points(frame.d);
    let [x0, y0, x1, y1] = pts.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]);
    let mut c = Canvas { out: String::new(), bb: [x0, y0, x1, y1], ink, hand: hand(get, false), dry: false };
    let (d, dash) = (c.place(frame.d, 1.0, 0.0, 0.0, 2.5), if status == "uncertain" { dashes(&pts) } else { String::new() });
    let _ = write!(c.out, "<path d=\"{d}\" fill=\"{fill}\" stroke=\"{ink}\" stroke-width=\"5\"{dash}/>");
    for (x, y) in tips(&pts, 5.0) {
        c.bb = [c.bb[0].min(x), c.bb[1].min(y), c.bb[2].max(x), c.bb[3].max(y)];
    }
    let (x, y) = (100.0, 100.0 + frame.dy);
    c.ink = inked(look, fill, ink);
    if !c.device(&get("emblem"), x, y, (72.0, 48.0), 4.5, false) {
        if let Some(icon) = icon(&mode, &get("icon")) {
            c.art(icon, 1.0, x, y, 4.5, (frame.bx, frame.by), false);
        }
    }
    c.ink = ink;
    if let Some(n) = RANKS.iter().position(|r| *r == rank) {
        c.solid(MARKS[n], 1.2, x, y0 - 28.0);
    }
    if ["deceased", "exiled"].contains(&status.as_str()) {
        c.stroke(&format!("M{},{} L{},{}", x0 - 8.0, y1 + 8.0, x1 + 8.0, y0 - 8.0), 1.0, 0.0, 0.0, 5.0, "");
    }
    if status == "exiled" {
        c.stroke(&format!("M{},{} L{},{}", x0 - 8.0, y0 - 8.0, x1 + 8.0, y1 + 8.0), 1.0, 0.0, 0.0, 5.0, "");
    }
    // the labels stand on the paper, so they are in the look's ink, clear of a slash whether there is one or not
    c.ink = look.ink;
    let (mut low, mut foot) = (c.bb[3].max(y1 + 10.0) + 3.0, span(&pts, x).1);
    for (key, cap) in LABELS {
        for (n, line) in broken(&get(key).trim().chars().take(most).collect::<String>(), c.hand, cap, WRAP).iter().enumerate() {
            low += if n == 0 { 5.0 } else { 0.0 };
            c.text(line, x, low + cap / 2.0, cap, 0.0);
            low += cap * 1.3;
            foot = low;
        }
    }
    c.image(&get("image"), x);
    let across: Vec<(f64, f64)> = pts.iter().map(|p| (p.1, p.0)).collect();
    let [x0, y0, x1, y1] = c.bb;
    Card { area: [x0 - 4.0, y0 - 4.0, x1 - x0 + 8.0, y1 - y0 + 8.0], out: c.out, sides: span(&across, TIE), foot }
}

/// One person alone, as a picture: the tiles of the pickers.
pub fn render(get: &dyn Fn(&str) -> String) -> String {
    card(&[(0, get)], 0)
}

/// Person `i` as the tree draws them, with the colour of their group: the preview beside the form.
pub fn card(units: &[Unit], i: usize) -> String {
    let (get, dye) = (units[i].1, dyed(units).swap_remove(i));
    let card = draw(get, &dye, MAX_LABEL);
    document(card.area, scale(get), &esc(&describe(get)), &card.out)
}

/// The tree without what its collapsed persons hide, and which persons each symbol represents, itself first, as
/// `symbol::arrange`. A collapsed person keeps their partners and hides all others below, the partners' children too; a
/// collapsed partner hides their own. A group keeps the colour that it has in the whole tree.
pub fn arrange<T>(units: &[Unit], with: impl FnOnce(&[Unit], &[Vec<usize>]) -> T) -> T {
    let ((up, beside), mut colours) = (family(units), coloured(units));
    let shut = |i: usize| units[i].1("collapsed") == "1";
    // whose symbol each person is shown by
    let mut by: Vec<usize> = vec![];
    for i in 0..units.len() {
        by.push(match up[i] {
            Some(p) if by[p] != p => by[p],
            Some(p) if !beside[i] => [up[p].filter(|_| beside[p]), Some(p)].into_iter().flatten().find(|&p| shut(p)).unwrap_or(i),
            _ => i,
        });
    }
    let mut places: Vec<Vec<usize>> = vec![vec![]; units.len()];
    by.iter().enumerate().for_each(|(i, &p)| places[p].push(i));
    places.retain(|p| !p.is_empty());
    let gets: Vec<_> = places
        .iter()
        .map(|p| {
            let (get, colour) = (units[p[0]].1, colours[p[0]].take());
            move |k: &str| match (k, &colour) {
                ("fill", Some(_)) => "custom".into(),
                ("colour", Some(colour)) => colour.clone(),
                ("units", _) => p.len().to_string(),
                _ => get(k),
            }
        })
        .collect();
    let list: Vec<Unit> = places.iter().zip(&gets).map(|(p, get)| (units[p[0]].0, get as _)).collect();
    with(&list, &places)
}

/// A person and their partners, who stand in one row, and the children under them: one box of the tree. It is drawn with
/// 100 midway between the outermost points that its lines to children start from, as `symbol::layout` centres it by that.
struct Block {
    depth: usize,
    area: [f64; 4],
    /// Each person in it, the person first, and how far right of where their card was drawn they stand.
    row: Vec<(usize, f64)>,
    /// From left to right, the point the lines to some of the children start from, and these children.
    broods: Vec<((f64, f64), Vec<usize>)>,
}

/// The blocks of a tree, each ahead of those under it, and each one's children in the order of the points that they hang from.
fn blocks(units: &[Unit], cards: &[Card]) -> Vec<Block> {
    let (up, beside) = family(units);
    let (mut partners, mut children) = (vec![vec![]; units.len()], vec![vec![]; units.len()]);
    for (i, p) in up.iter().enumerate().filter_map(|(i, p)| Some((i, (*p)?))) {
        let joined = if beside[i] { &mut partners } else { &mut children };
        joined[p].push(i);
    }
    let mut blocks = vec![];
    let mut next: Vec<(usize, usize)> = (0..units.len()).rev().filter(|&i| up[i].is_none()).map(|i| (0, i)).collect();
    while let Some((depth, i)) = next.pop() {
        let [left, top, wide, high] = cards[i].area;
        let (mut row, mut area) = (vec![(i, 0.0)], [left, top, left + wide, top + high]);
        let mut broods = vec![((100.0, cards[i].foot), std::mem::take(&mut children[i]))];
        for (n, &j) in partners[i].iter().enumerate() {
            let [left, top, wide, high] = cards[j].area;
            // the first to the right, the second to the left, and so on, and the couple's children between the two cards
            let (at, middle) = if n % 2 == 0 { (area[2] + BOND - left, area[2] + BOND / 2.0) } else { (area[0] - BOND - left - wide, area[0] - BOND / 2.0) };
            row.push((j, at));
            broods.push(((middle, TIE), std::mem::take(&mut children[j])));
            area = [area[0].min(at + left), area[1].min(top), area[2].max(at + left + wide), area[3].max(top + high)];
        }
        broods.retain(|b| !b.1.is_empty());
        broods.sort_by(|a, b| a.0 .0.total_cmp(&b.0 .0));
        next.extend(broods.iter().flat_map(|b| &b.1).rev().map(|&j| (depth + 1, j)));
        let by = broods.first().zip(broods.last()).map_or(0.0, |(a, b)| 100.0 - (a.0 .0 + b.0 .0) / 2.0);
        row.iter_mut().for_each(|p| p.1 += by);
        broods.iter_mut().for_each(|b| b.0 .0 += by);
        blocks.push(Block { depth, area: [area[0] + by, area[1], area[2] - area[0], area[3] - area[1]], row, broods });
    }
    blocks
}

/// The clear ground between two partners: the line between them is long enough to tell its pattern.
const BOND: f64 = 56.0;

/// The clear ground between two levels that lines turn at, and how near one another two lines may pass.
const STEP: f64 = 28.0;

/// How far above the next row the lowest level is: the line down to each child is long enough to tell its pattern.
const FALL: f64 = 50.0;

/// The level that the lines of each group of children turn at, 0 the highest: the start of its lines and how far left and
/// right its children stand, from left to right. A group whose children reach past the start of the next group's lines turns
/// lower than that one, and no line crosses or lies on one of another group. It can reach past its neighbours on one side
/// only, as the children stand in the order of the starts, so nobody is lower than another in a circle.
fn levels(broods: &[(f64, f64, f64)]) -> Vec<usize> {
    let n = broods.len();
    let (mut left, mut right) = (vec![0; n], vec![0; n]);
    for g in (0..n).rev() {
        right[g] = (g + 1..n).take_while(|&h| broods[g].2 > broods[h].0 - STEP).map(|h| right[h] + 1).max().unwrap_or(0);
    }
    for g in 0..n {
        left[g] = (0..g).rev().take_while(|&h| broods[g].1 < broods[h].0 + STEP).map(|h| left[h] + 1).max().unwrap_or(0);
    }
    left.into_iter().zip(right).map(|(l, r)| l.max(r)).collect()
}

/// Whether the children under a block stand in a column: several, all of the same parents, where one of these or the tree
/// says so.
fn column(units: &[Unit], block: &Block) -> bool {
    let [(_, under)] = &block.broods[..] else { return false };
    let own = [over(units, under[0]), Some(block.row[0].0)].into_iter().flatten().map(|i| knob(units[i].1, "layout", "", &WAYS));
    under.len() > 1 && own.chain([knob(units[0].1, "flow", "", &WAYS)]).find(|way| !way.is_empty()) == Some(WAYS[1].0)
}

/// How person `i` is joined to the one above, as drawn: a partner who is not drawn beside that person is drawn as a child.
fn joined(units: &[Unit], beside: &[bool], i: usize) -> usize {
    Some(tie(units[i].1)).filter(|&k| beside[i] || !TIES[k].2).unwrap_or(0)
}

/// What the key of a tree shows, as `symbol::legend`: each thing that the tree shows, once. A tree that shows no more than
/// one kind of frame and plain lines under their usual name has no key, as nobody in it differs from another. The colour of
/// a person in no group has no name to give.
fn legend(units: &[Unit], look: &Style) -> Vec<Item> {
    let top = units[0].1;
    let (mode, (up, beside)) = (top("mode"), family(units));
    let pack = preset(&mode);
    let swatch = |g: Group| {
        let (fill, ink) = dye(look, Some(&g.colour));
        (format!("<path d=\"M0,0 L48,0 L48,32 L0,32 Z\" fill=\"{fill}\" stroke=\"{ink}\" stroke-width=\"4\"/>"), [-2.0, -2.0, 52.0, 36.0], 1.0, g.name)
    };
    let mut items: Vec<Item> = showing(units).into_iter().map(swatch).collect();
    let ties: HashSet<usize> = (0..units.len()).filter(|&i| up[i].is_some()).map(|i| joined(units, &beside, i)).collect();
    for (id, pattern, _) in (0..TIES.len()).filter(|k| ties.contains(k)).map(|k| TIES[k]) {
        items.extend(term(top, pack.ties, id).map(|words| (wire("M0,0 L72,0", look.line, pattern, look.paper), [0.0, -10.0, 72.0, 20.0], 1.0, words)));
    }
    let plain = ties.is_empty() || ties.len() == 1 && ties.contains(&0) && sizename(&|_: &str| top("keynames"), TIES[0].0).is_none();
    // a mark or an icon alone, and a frame without a colour, with a status or none, shrunk to a row
    let alone = |paint: &dyn Fn(&mut Canvas)| {
        let mut c = Canvas { out: String::new(), bb: [f64::MAX, f64::MAX, f64::MIN, f64::MIN], ink: look.ink, hand: hand(top, false), dry: false };
        paint(&mut c);
        let [x0, y0, x1, y1] = c.bb;
        (c.out, [x0, y0, x1 - x0, y1 - y0], round((ROW / (y1 - y0)).min(0.8)))
    };
    let framed = |folk: &str, status: &str| {
        let card = draw(&|k: &str| match k { "folk" => folk.into(), "status" => status.into(), "mode" => mode.clone(), "style" => top(k), _ => String::new() }, &dye(look, None), 0);
        (card.out, card.area, round((ROW / card.area[3]).min(0.45)))
    };
    let symbols: Vec<&Unit> = units.iter().filter(|u| instead(u.1).is_none()).collect();
    let shown = |key: &str| symbols.iter().filter(|u| key != "icon" || !draws(&u.1("emblem"))).map(|u| u.1(key)).collect::<HashSet<_>>();
    let (ranks, statuses, icons) = (shown("rank"), shown("status"), shown("icon"));
    let folks: HashSet<&str> = shown("folk").iter().map(|id| pack.frames.iter().find(|f| f.0 == id).unwrap_or(&pack.frames[0]).0).collect();
    let mut put = |(picture, area, k): (String, [f64; 4], f64), words: String| items.push((picture, area, k, words));
    for (id, mark) in RANKS.iter().zip(MARKS).filter(|r| ranks.contains(*r.0)) {
        put(alone(&|c| c.solid(mark, 1.2, 0.0, 0.0)), term(top, pack.ranks, id).unwrap_or_default());
    }
    for (id, words) in STATUSES.iter().filter(|s| statuses.contains(s.0)) {
        put(framed("", id), words.to_string());
    }
    for (id, words) in pack.frames.iter().filter(|f| folks.contains(f.0)) {
        put(framed(id, ""), words.to_string());
    }
    let room = frame(&mode, "");
    for (id, words) in pack.icons.iter().filter(|i| icons.contains(i.0)) {
        if let Some(art) = icon(&mode, id) {
            put(alone(&|c| c.art(art, 1.0, 0.0, 0.0, 4.5, (room.bx, room.by), false)), words.to_string());
        }
    }
    // the custom icons last, in the order the tree first shows them, by their names as in the key of a unit chart
    let mut own = HashSet::new();
    for get in symbols.iter().map(|u| u.1).filter(|get| draws(&get("emblem"))) {
        let (device, words) = (get("emblem"), named(get, "emblemname").unwrap_or_else(|| OWN[0].into()));
        if own.insert((device.clone(), words.clone())) {
            put(alone(&|c| _ = c.device(&device, 0.0, 0.0, (72.0, 48.0), 4.5, false)), words);
        }
    }
    if plain && items.len() <= ties.len() + 1 {
        items.clear();
    }
    items
}

/// The picture, its size and one box for each person, as `symbol::chart`.
pub fn chart(units: &[Unit]) -> (String, [f64; 2], Vec<[f64; 4]>) {
    let top = units[0].1;
    let look = style(top);
    // in a tree with too much text, every label is cut to what one line is drawn with
    let most = if crowded(units, &LABELS.map(|l| l.0)) { MAX_TEXT } else { MAX_LABEL };
    let cards: Vec<Card> = units.iter().zip(dyed(units)).map(|(u, dye)| draw(u.1, &dye, most)).collect();
    let blocks = blocks(units, &cards);
    let columns: Vec<usize> = blocks.iter().map(|b| usize::from(column(units, b))).collect();
    // the block that each person stands in
    let mut home = vec![0; units.len()];
    blocks.iter().enumerate().for_each(|(b, block)| block.row.iter().for_each(|p| home[p.0] = b));
    let mut shapes: Vec<(usize, [f64; 4])> = blocks.iter().map(|b| (b.depth, b.area)).collect();
    // laid out twice: which levels the lines need shows once everybody has a place to the left and right, and a block with no
    // room for its levels in the ground under it is then made taller, which moves nobody to the left or right
    let (mut spots, mut turns) = (vec![], vec![]);
    let mut at = vec![(0.0, 0.0); units.len()];
    for _ in 0..2 {
        spots = layout(&shapes, &columns);
        for (block, spot) in blocks.iter().zip(&spots) {
            block.row.iter().for_each(|&(i, x)| at[i] = (spot.0 + x, spot.1));
        }
        let reach = |(b, spot): (&Block, &(f64, f64, _, _))| levels(&b.broods.iter().map(|(from, under)| (spot.0 + from.0, at[under[0]].0 + 100.0, at[under[under.len() - 1]].0 + 100.0)).collect::<Vec<_>>());
        turns = blocks.iter().zip(&spots).map(reach).collect();
        for ((shape, block), turns) in shapes.iter_mut().zip(&blocks).zip(&turns) {
            shape.1[3] = block.area[3] + more(turns);
        }
    }
    let mut boxes: Vec<[f64; 4]> = cards.iter().zip(&at).map(|(c, at)| [at.0 + c.area[0], at.1 + c.area[1], c.area[2], c.area[3]]).collect();
    // how high each row reaches: the lines to it turn in the clear ground above that
    let mut heads = BTreeMap::new();
    for (shape, spot) in shapes.iter().zip(&spots) {
        let head = heads.entry(spot.3).or_insert(f64::MAX);
        *head = head.min(spot.1 + shape.1[1]);
    }
    let (mut lines, mut taken, (_, beside)) = (vec![String::new(); TIES.len()], boxes.clone(), family(units));
    let mut c = Canvas { out: String::new(), bb: [0.0; 4], ink: look.ink, hand: hand(top, false), dry: false };
    for ((block, spot), turns) in blocks.iter().zip(&spots).zip(&turns) {
        let head = block.broods.first().and_then(|b| heads.get(&spots[home[b.1[0]]].3)).copied().unwrap_or_default();
        let deepest = turns.iter().max().copied().unwrap_or(0);
        for (((x, y), under), turn) in block.broods.iter().zip(turns) {
            let (x, y, turn) = (round(spot.0 + x), round(spot.1 + y), round(head - FALL - (deepest - turn) as f64 * STEP));
            let ends: Vec<(usize, f64, f64)> = under.iter().map(|&j| (joined(units, &beside, j), round(at[j].0 + 100.0), round(boxes[j][1] - 5.0))).collect();
            // children who are all joined alike have the whole line in its pattern; others share a plain one, and only what
            // leads from that to each child is in the pattern of the child. What they share is drawn to the first and to the
            // last and not to each: a long row would draw it hundreds of times
            let shared = if ends.iter().all(|e| e.0 == ends[0].0) { ends[0].0 } else { 0 };
            let last = home[under[under.len() - 1]];
            let spine = spots[last].2.map(round);
            let (left, right, low) = ends.iter().fold((spine.unwrap_or(x).min(x), x, y), |m, e| (m.0.min(e.1), m.1.max(e.1), m.2.max(e.2)));
            taken.push([left - 6.0, y, right - left + 12.0, low - y]);
            if let Some(s) = spine {
                // in a column the line runs down the left of the children, and to each of them in the clear ground above
                let above = |b: usize| round(spots[b].1 + shapes[b].1[1] - DROP / 2.0);
                let _ = write!(lines[shared], "M{x},{y} L{x},{turn} L{s},{turn} L{s},{} ", above(last));
                for (n, (&j, (tie, to, end))) in under.iter().zip(ends).enumerate() {
                    let (from, low) = if n == 0 { (x.min(to), turn) } else { (s, above(home[j])) };
                    let _ = write!(lines[tie], "M{from},{low} L{to},{low} L{to},{end} ");
                }
                continue;
            }
            for (n, &(tie, to, end)) in ends.iter().enumerate() {
                let outer = n == 0 || n == ends.len() - 1;
                if outer {
                    let _ = write!(lines[shared], "M{x},{y} L{x},{turn} L{to},{turn} ");
                }
                let _ = if outer && tie == shared { write!(lines[tie], "L{to},{end} ") } else { write!(lines[tie], "M{to},{turn} L{to},{end} ") };
            }
        }
        for (n, &(j, x)) in block.row.iter().enumerate().skip(1) {
            // the neighbour toward the middle is the partner before the last one, or the person
            let (i, near) = block.row[n.saturating_sub(2)];
            let (l, r, near, far) = if n % 2 == 1 { (i, j, near, x) } else { (j, i, x, near) };
            let (from, to, y) = (round(spot.0 + near + cards[l].sides.1), round(spot.0 + far + cards[r].sides.0), round(spot.1 + TIE));
            let middle = round(spot.0 + (near + cards[l].area[0] + cards[l].area[2] + far + cards[r].area[0]) / 2.0);
            // drawn from the middle out, so that a line to the children starts from a dash
            let _ = write!(lines[tie(units[j].1)], "M{middle},{y} L{from},{y} M{middle},{y} L{to},{y} ");
            if block.row.len() > 2 {
                c.text(&n.to_string(), middle, y - 18.0, 14.0, 0.0);
            }
        }
    }
    // the lines to children first, as those between partners go over where they start
    let wires: String = (0..TIES.len()).filter(|&k| !lines[k].is_empty()).map(|k| wire(lines[k].trim_end(), look.line, TIES[k].1, look.paper)).collect();
    let mut body = c.out;
    for (card, at) in cards.iter().zip(&at) {
        let _ = write!(body, "<g transform=\"translate({},{})\">{}</g>", round(at.0), round(at.1), card.out);
    }
    let [mut x0, y0, mut x1, mut y1] = taken.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |m, b| [m[0].min(b[0]), m[1].min(b[1]), m[2].max(b[0] + b[2]), m[3].max(b[1] + b[3])]);
    let items = if top("legend") == "1" { legend(units, look) } else { vec![] };
    if !items.is_empty() {
        let key = |wide: f64, dry: bool| {
            let mut c = Canvas { out: String::new(), bb: [0.0; 4], ink: look.ink, hand: hand(top, false), dry };
            let (right, bottom) = grid(&mut c, &items, wide);
            (c.out, right.max(c.bb[2]), bottom.max(c.bb[3]))
        };
        let (wide, [kx, ky, right, foot]) = place(&taken, [x0, x1, y1], boxes[0][1] + boxes[0][3], |wide| key(wide, true));
        let _ = write!(body, "<g transform=\"translate({},{})\">{}</g>", round(kx), round(ky), key(wide, false).0);
        (x0, x1, y1) = (x0.min(kx), x1.max(right), y1.max(foot));
    }
    // with a little more ground at the foot: a seal pressed on the border reaches that far up
    let bb = [x0, y0, x1, y1 + 10.0];
    let mut c = Canvas { out: String::new(), bb, ink: look.ink, hand: hand(top, true), dry: false };
    let m = decorate(&mut c, top, look);
    let [x0, y0, x1, y1] = [c.bb[0] - m, c.bb[1] - m, c.bb[2] + m, c.bb[3] + m];
    for b in &mut boxes {
        (b[0], b[1]) = (b[0] - x0, b[1] - y0);
    }
    (document([x0, y0, x1 - x0, y1 - y0], scale(top), &esc(&describe_chart(units)), &(c.out + &wires + &body)), [x1 - x0, y1 - y0], boxes)
}

/// How much more ground lines need that turn at these levels than there is under every row. The highest is a little below the
/// foot of the row.
fn more(turns: &[usize]) -> f64 {
    turns.iter().max().map_or(0.0, |&deepest| FALL + 20.0 + deepest as f64 * STEP - DROP)
}

/// The issues listed under the tree, each one sentence.
pub fn checks(units: &[Unit]) -> Vec<String> {
    let (up, beside) = family(units);
    let (look, groups) = (style(units[0].1), showing(units));
    let mut out = vec![];
    for i in (0..units.len()).filter(|&i| TIES[tie(units[i].1)].2 && !beside[i]) {
        let (place, drawn) = if up[i].is_none() { ("at the top of the tree", "top person") } else { ("under another partner", "child") };
        out.push(format!("{}: a partner can't be {place}. This person is drawn as a {drawn}.", called(units[i].1)));
    }
    for g in groups.iter().filter(|g| g.own.len() > 1) {
        out.push(format!("{}: {} different custom colours in one group. The first one on the tree is used.", g.name, g.own.len()));
    }
    let mut colours: Vec<(&str, Vec<&str>)> = vec![];
    for g in &groups {
        match colours.iter_mut().find(|c| c.0 == g.colour) {
            Some(c) => c.1.push(&g.name),
            None => colours.push((&g.colour, vec![&g.name])),
        }
    }
    for (_, names) in colours.iter().filter(|c| c.1.len() > 1) {
        out.push(format!("{} have the same colour.", listed(names, "groups")));
    }
    // a custom colour is judged once for a group, and for each person in none
    let alone: Vec<(String, String, Vec<usize>)> = (0..units.len()).filter(|&i| named(units[i].1, "group").is_none()).filter_map(|i| Some((called(units[i].1), custom(units[i].1)?, vec![i]))).filter(|p| instead(units[p.2[0]].1).is_none()).collect();
    for (who, colour, _) in &alone {
        if let Some(g) = groups.iter().find(|g| g.colour == *colour) {
            out.push(format!("{who}: this person is in no group, but has the colour of {}.", g.name));
        }
    }
    for (who, colour, persons) in groups.into_iter().filter(|g| !g.own.is_empty()).map(|g| (g.name, g.colour, g.who)).chain(alone) {
        let icon = |&i: &usize| {
            let (get, emblem) = (units[i].1, units[i].1("emblem"));
            if draws(&emblem) { picture(&emblem).is_none() } else { icon(&get("mode"), &get("icon")).is_some() }
        };
        let (ratio, what) = if look.outline {
            (contrast(&colour, look.paper), "the custom colour is too faint on the background")
        } else if persons.iter().any(icon) {
            (contrast(inked(look, &colour, look.ink), &colour), "the icon is too faint on the custom colour")
        } else {
            continue;
        };
        if ratio < 3.0 {
            // a ratio just under 3 to 1 shown as 2.9, never as 3.0
            out.push(format!("{who}: {what} (contrast {:.1}:1, needs 3:1).", ratio.min(2.9)));
        }
    }
    let names = units[0].1("keynames");
    let known = |id: &str| TIES.iter().map(|t| t.0).chain(RANKS.iter().copied()).any(|k| sizename(&|_: &str| format!("{id}=x"), k).is_some());
    let mut odd: Vec<String> = vec![];
    for id in names.split(',').filter_map(|p| p.split('=').next()).map(str::trim).filter(|id| !id.is_empty() && !known(id)) {
        let id = format!("\"{}\"", id.chars().take(MAX_TEXT).collect::<String>());
        // shortcut: past a thousand of them the rest are not counted, only a link written by hand has as many
        if odd.len() < 1000 && !odd.contains(&id) {
            odd.push(id);
        }
    }
    if !odd.is_empty() {
        let names: Vec<&str> = odd.iter().map(String::as_str).collect();
        out.push(format!("Names in the key: {} {}.", listed(&names, "entries"), if odd.len() == 1 { "isn't a line or a mark" } else { "aren't lines or marks" }));
    }
    if crowded(units, &LABELS.map(|l| l.0)) {
        out.push(format!("This tree has too much text. Labels are cut to {MAX_TEXT} characters."));
    }
    out
}

/// Names as a sentence lists them: "a", "a and b", "a, b and c", "a, b and 7 more groups".
fn listed(names: &[&str], what: &str) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [first @ .., last] if first.len() < 3 => format!("{} and {last}", first.join(", ")),
        _ => format!("{} and {} more {what}", names[..2].join(", "), names.len() - 2),
    }
}

/// The names of the tree's groups, each once: what the group field suggests.
pub fn groups(units: &[Unit]) -> Vec<String> {
    houses(units).into_iter().map(|g| g.name).collect()
}

/// The fields a new person starts with, added from the person with these `fields` by the button `what`: the frame, and for a
/// child or a sibling the group.
pub fn fresh(fields: &str, what: &str) -> String {
    let own = |keys: &[&str]| fields.split('&').filter(|f| keys.contains(&f.split('=').next().unwrap_or_default())).collect::<Vec<_>>().join("&");
    match what {
        "partner" => format!("{}&tie=spouse", own(&["folk"])),
        _ => own(&["folk", "group"]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::symbol::tests::{check, dice, inside, paths, placed, LONG};
    use crate::symbol::{viewbox, MAX_UNITS};

    /// Hands `with` a tree of persons, each a depth and its fields as a link writes them, with the settings `look` behind them.
    pub fn list<T>(look: &str, tree: &[(usize, &str)], with: impl FnOnce(&[Unit]) -> T) -> T {
        let read = |fields: &str| crate::symbol::fields(fields);
        let look = read(look);
        let own: Vec<_> = tree.iter().map(|p| read(p.1)).collect();
        let gets: Vec<_> = own.iter().map(|own| |k: &str| own.iter().chain(&look).find(|f| f.0 == k).map_or(String::new(), |f| f.1.clone())).collect();
        with(&tree.iter().zip(&gets).map(|(p, get)| (p.0, get as _)).collect::<Vec<Unit>>())
    }

    /// The example of the design: who is whose partner, and what each target says.
    const ALDO: &[(usize, &str)] = &[(0, "name=Aldo"), (1, "name=Berta&tie=spouse"), (2, "name=Cuno"), (2, "name=Dora&tie=adopted"), (1, "name=Egon&tie=natural"), (1, "name=Falk&tie=sworn")];

    #[test]
    fn a_tree_is_read_as_it_is_written() {
        for pack in PACKS {
            list(&format!("mode={}&title=House+Aldo", pack.mode), ALDO, |tree| {
                let seats: Vec<String> = (0..tree.len()).map(|i| seat(tree, i)).collect();
                assert_eq!(seats, ["generation 1", "partner of Aldo", "generation 2", "generation 2", "generation 2", "generation 2"]);
                (0..tree.len()).for_each(|i| drop(check(&card(tree, i))));
                let (svg, size, boxes) = chart(tree);
                assert!(svg.starts_with("<svg ") && svg.ends_with("</g></svg>") && !svg.contains("NaN") && !svg.contains("inf"));
                assert!(boxes.len() == tree.len() && size.iter().all(|s| s.is_finite()));
                assert_eq!(describe_chart(tree), "House Aldo: family tree, 6 persons");
            });
        }
    }

    /// Trees of every shape, each with what it shows.
    #[rustfmt::skip]
    const SHAPES: &[(&str, &[(usize, &str)])] = &[
        ("A house of three generations, with every line", &[
            (0, "name=Aldo Brand&role=Baron of Brandt&dates=2302 to 2379&group=Brand&rank=head&status=deceased"), (1, "name=Berta Stolz&dates=2310 to 2381&group=Stolz&tie=spouse&status=deceased"),
            (2, "name=Cuno Brand&role=Baron of Brandt&dates=2331&group=Brand&rank=head"), (3, "name=Hanna Falk&group=Falk&tie=spouse"), (4, "name=Ida Brand&group=Brand&rank=heir"), (4, "name=Jost Brand&group=Brand"),
            (2, "name=Dora&role=Ward of the house&group=Brand&tie=adopted"), (2, "name=Emil Brand&group=Brand&status=exiled"),
            (1, "name=Egon Aldosson&group=Brand&tie=natural"), (1, "name=Falk Reuter&role=Steward&tie=sworn&rank=regent"), (1, "name=Gerda Lenz&role=Castellan&tie=successor&status=uncertain")]),
        ("Several partners, each couple with children, and children of the person alone", &[
            (0, "name=Aldo&group=Brand"), (1, "name=First wife&group=Stolz&tie=spouse"), (2, "name=Anna&group=Brand"), (2, "name=Arno&group=Brand"), (2, "name=Alma&group=Brand"),
            (1, "name=Second wife&group=Falk&tie=spouse"), (2, "name=Bodo&group=Brand"), (1, "name=Consort&group=Lenz&tie=consort"), (2, "name=Clara&group=Brand&tie=natural"), (2, "name=Curt&group=Brand&tie=natural"),
            (1, "name=Dirk&group=Brand&tie=adopted"), (1, "name=Dina&group=Brand"), (1, "name=Fourth wife&tie=spouse"), (2, "name=Edda&group=Brand")]),
        ("Children far to one side, so that the lines turn at several levels", &[
            (0, "name=Aldo&group=Brand"), (1, "name=First&tie=spouse"), (2, "name=A1"), (1, "name=Second&tie=spouse"), (2, "name=B1"), (2, "name=B2"), (2, "name=B3"), (2, "name=B4"), (2, "name=B5"), (2, "name=B6"),
            (1, "name=Third&tie=spouse"), (2, "name=C1"), (1, "name=Fourth&tie=spouse"), (2, "name=D1"), (1, "name=Son of Aldo alone")]),
        ("A couple with one child, who has a partner and children", &[(0, "name=Aldo&group=Brand"), (1, "name=Berta&tie=spouse"), (2, "name=Cuno&group=Brand"), (3, "name=Hanna&tie=consort"), (4, "name=Ida&group=Brand"), (3, "name=Jost&group=Brand")]),
        ("Several top persons, one of them a partner with nobody above, and a partner of a partner", &[
            (0, "name=Aldo&group=Brand"), (1, "name=Berta&tie=spouse"), (2, "name=Partner of Berta&tie=spouse"), (2, "name=Cuno&group=Brand"), (0, "name=Partner of nobody&tie=spouse&group=Falk"), (1, "name=Dora&group=Falk"), (0, "name=Emil")]),
        ("A chain of command", &[(0, "name=Colonel"), (1, "name=Major"), (2, "name=Captain Orth"), (2, "name=Captain Pohl"), (2, "name=Lieutenant Quast&tie=adopted"), (1, "name=Surgeon&tie=sworn")]),
        ("One person", &[(0, "name=Aldo&group=Brand&rank=head")]),
    ];

    /// Move left and Move right take a partner one place that way in the row, past the partner drawn there, and a child past
    /// the next child of the same parents.
    #[test]
    fn a_move_goes_the_way_it_says() {
        let tree = [(0, "name=Aldo"), (1, "tie=spouse"), (2, ""), (1, "name=Egon"), (1, "tie=consort"), (1, "tie=spouse"), (2, ""), (1, "tie=spouse"), (1, "name=Falk"), (1, "tie=spouse")];
        let row = |tree: &[Unit]| {
            let boxes = chart(tree).2;
            let mut row: Vec<usize> = (0..tree.len()).filter(|&i| i == 0 || partner(tree, i)).collect();
            row.sort_by(|&a, &b| boxes[a][0].total_cmp(&boxes[b][0]));
            row
        };
        list("mode=tree", &tree, |tree| {
            let before = row(tree);
            assert_eq!(before, [7, 4, 0, 1, 5, 9]);
            for (n, &i) in before.iter().enumerate().filter(|p| *p.1 > 0) {
                for left in [true, false] {
                    let next = if left { (0..n).rev().find(|&m| before[m] > 0) } else { (n + 1..before.len()).find(|&m| before[m] > 0) };
                    let spots = sideways(tree, i, left);
                    assert_eq!(spots.is_some(), next.is_some(), "person {i}, left: {left}");
                    let (Some(spots), Some(next)) = (spots, next) else { continue };
                    let order = crate::symbol::reassign(tree, &spots).unwrap();
                    let moved: Vec<Unit> = order.iter().map(|o| (o.0, tree[o.1].1)).collect();
                    let mut wanted = before.clone();
                    wanted.swap(n, next);
                    assert_eq!(row(&moved).iter().map(|&i| order[i].1).collect::<Vec<_>>(), wanted, "person {i}, left: {left}");
                }
            }
            assert_eq!([sideways(tree, 3, true), sideways(tree, 3, false)], [None, Some(vec![(3, Spot::After(8))])]);
            assert_eq!([sideways(tree, 0, true), sideways(tree, 2, false)], [None, None]);
        });
    }

    /// The line to one partner has no number, and the lines to several each have one.
    #[test]
    fn several_partners_are_numbered() {
        let numbers = |tree: &[(usize, &str)]| list("mode=tree", tree, |tree| paths(&chart(tree).0).iter().filter(|p| !p.0.contains("stroke")).count());
        assert_eq!([numbers(&[(0, ""), (1, "tie=spouse")]), numbers(&[(0, ""), (1, "tie=spouse"), (1, "tie=spouse")])], [0, 2]);
    }

    /// A drop on the edge of a child puts a person beside that child, also where a partner of the parent stands over the child:
    /// the two are no column.
    #[test]
    fn a_partner_makes_no_column() {
        use crate::symbol::{aim, Laid};
        for (flow, sides) in [("", ["left", "under", "right"]), ("vertical", ["under"; 3])] {
            list(&format!("mode=tree&flow={flow}"), &[(0, ""), (1, ""), (1, ""), (1, "tie=spouse"), (0, "")], |tree| {
                let boxes = chart(tree).2;
                let laid: Vec<(usize, Laid)> = tree.iter().zip(&boxes).enumerate().map(|(i, (p, b))| (p.0, Laid { rect: *b, individual: false, units: vec![i] })).collect();
                let [x, y, w, h] = boxes[2];
                assert_eq!(boxes[3][0] < x + w && x < boxes[3][0] + boxes[3][2], flow.is_empty(), "whether the partner stands over the child");
                assert_eq!([0.04, 0.5, 0.96].map(|share| aim(&laid, &[4], (x + w * share, y + h / 2.0), false)), sides.map(|side| Some((2, side))));
            });
        }
    }

    /// A new person is blank but for the frame, and the group of the person that a child or a sibling was added from.
    #[test]
    fn a_new_person_is_blank() {
        let aldo = "name=Aldo&folk=manling&group=House+Aldo&tie=adopted&collapsed=1";
        assert_eq!([fresh(aldo, "add"), fresh(aldo, "sibling"), fresh(aldo, "partner")], ["folk=manling&group=House+Aldo", "folk=manling&group=House+Aldo", "folk=manling&tie=spouse"]);
    }

    /// Every option of every pick-one field draws, in every preset, and no two frames, icons, marks or statuses alike.
    #[test]
    fn every_choice_draws() {
        for pack in PACKS {
            for (name, items) in choices(pack.mode) {
                let mut seen = HashSet::new();
                for (id, _) in &items {
                    let fields = format!("{name}={id}&colour=%23c9a227&group=Brand");
                    let (svg, size) = list(&format!("mode={}&{name}={id}", pack.mode), &[(0, "name=Aldo"), (1, &fields)], |tree| {
                        check(&render(tree[1].1));
                        let (svg, size, boxes) = chart(tree);
                        assert!(!svg.contains("NaN") && !svg.contains("inf") && boxes.len() == 2, "{name}={id}");
                        (card(tree, 1), size)
                    });
                    check(&svg);
                    assert!(size.iter().all(|s| s.is_finite() && *s > 100.0));
                    seen.insert(svg.split_once("</title>").unwrap().1.to_string());
                }
                if ["folk", "icon", "status", "rank"].contains(&name) {
                    assert_eq!(seen.len(), items.len(), "{}: two options of {name} look the same", pack.mode);
                }
            }
            for (id, pattern, _) in TIES {
                let svg = list(&format!("mode={}", pack.mode), &[(0, ""), (1, &format!("tie={id}"))], |tree| chart(tree).0);
                let look = &kit(pack.mode).looks[0];
                assert!(svg.contains(&wire("M", look.line, pattern, look.paper).split("stroke=").nth(1).unwrap().split("/>").next().unwrap().to_string()), "{id} is not drawn {pattern}");
            }
        }
    }

    /// Whatever a link or a file puts in a field of a person or of the settings, the picture stays a picture: no markup, no
    /// number that is none, no text past its cap, and nothing fetched from elsewhere.
    #[test]
    fn hostile_input_stays_inert() {
        let bad = "\"/><script>\u{1}1e999NaN\u{fffe}";
        let far = format!("M0,0 {}Z", "L1e999,5 LNaN,3 L9,1 L-7,4 ".repeat(400));
        let values = [bad, &bad.repeat(300), &far, "1e999", "NaN", "-1e999", "picture:0123456789abcdef", "data:image/svg+xml;base64,PHN2Zz4=", "data:image/png;base64,\"/><script>", "\n\n\u{1F525}\u{4e2d}\u{6587}\n"];
        let person = ["name", "role", "dates", "notes", "folk", "icon", "emblem", "emblemname", "image", "imageonly", "status", "rank", "tie", "group", "fill", "colour", "layout", "collapsed", "scale"];
        for key in person.into_iter().chain(["mode", "style", "title", "flow", "lettering", "crest", "crestown", "footer", "legend", "keynames"]) {
            for value in values {
                for pack in PACKS {
                    let get = |k: &str| match k {
                        _ if k == key => value.to_string(),
                        "mode" => pack.mode.into(),
                        "fill" => "custom".into(),
                        "crest" => "own".into(),
                        "legend" | "imageonly" => "1".into(),
                        // the name of a custom icon is read only where there is one
                        "emblem" if key == "emblemname" => "M0,0 L9,0 L9,9 Z".into(),
                        _ => String::new(),
                    };
                    let tree: [Unit; 4] = [(0, &get), (1, &get), (7, &get), (2, &get)];
                    let (svg, size, boxes) = chart(&tree);
                    assert!(boxes.len() == 4 && size[0] < 9000.0 && size[1] < 9000.0, "{key}: text is capped: {size:?}");
                    check(&render(&get));
                    checks(&tree);
                    arrange(&tree, |tree, _| drop(chart(tree)));
                    assert!(describe(&get).chars().count() < 300);
                    for svg in [svg, card(&tree, 2)] {
                        // all but the title, where text is written as text, escaped
                        let drawing = svg.split_once("</title>").unwrap().1;
                        assert!(!svg.contains("<script") && !svg.chars().any(|c| c.is_control() || c == '\u{fffe}'), "{key}: {svg:.300}");
                        assert!(!drawing.contains("1e999") && !drawing.contains("NaN") && !drawing.contains("inf") && !drawing.contains("<image"), "{key}: {svg:.300}");
                    }
                    assert!(groups(&tree).iter().all(|g| g.chars().count() <= MAX_TEXT));
                    assert!((0..4).all(|i| seat(&tree, i).chars().count() < 80) && describe_chart(&tree).chars().count() < 100);
                }
            }
        }
    }

    /// A group has one colour: the first custom one that a person in it gives, else the next of the look's, whatever the
    /// capitals of its name. A person in no group has none, or a custom one alone.
    #[test]
    fn groups_have_their_colours() {
        let tree = &[(0, "group=Brand"), (0, "group=Falk&fill=custom&colour=red"), (0, "group=BRAND+"), (0, ""), (0, "fill=custom&colour=%23123456"), (0, "group=falk&fill=custom&colour=%23abcdef"), (0, "group=Falk&fill=custom&colour=%23000000"), (0, "group=Lenz&colour=%23abcdef")];
        let fills = |look: &str| list(look, tree, |tree| (dyed(tree), groups(tree)));
        let plain = &kit("").looks[0];
        let (dyes, names) = fills("mode=tree");
        assert_eq!(names, ["Brand", "Falk", "Lenz"]);
        assert_eq!(dyes.iter().map(|d| d.0.as_str()).collect::<Vec<_>>(), [plain.tones[0][0], "#abcdef", plain.tones[0][0], "none", "#123456", "#abcdef", "#abcdef", plain.tones[2][0]]);
        assert!(dyes.iter().all(|d| d.1 == plain.ink));
        assert_eq!(["#000000", "#ffffff", "none"].map(|fill| inked(plain, fill, plain.ink)), [plain.paper, plain.ink, plain.ink]);
        // in a look of outlines, the colour is the outline's
        let ranger = kit("").looks.iter().find(|s| s.outline).unwrap();
        let (dyes, _) = fills(&format!("mode=tree&style={}", ranger.id));
        assert!(dyes.iter().all(|d| d.0 == "none"));
        assert_eq!(dyes.iter().map(|d| d.1.as_str()).collect::<Vec<_>>(), [ranger.tones[0][2], "#abcdef", ranger.tones[0][2], ranger.ink, "#123456", "#abcdef", "#abcdef", ranger.tones[2][2]]);
        // the look's twelve, and then from the first again; where its tones are alike each is there once, and never the paper's
        let many: Vec<String> = (0..13).map(|n| format!("group={n}")).collect();
        for pack in PACKS {
            for look in kit(pack.mode).looks {
                let dyes = list(&format!("mode={}&style={}", pack.mode, look.id), &many.iter().map(|g| (0, g.as_str())).collect::<Vec<_>>(), dyed);
                let drawn: Vec<&str> = dyes.iter().map(|d| if look.outline { d.1.as_str() } else { d.0.as_str() }).collect();
                let again = drawn.iter().skip(1).position(|d| *d == drawn[0]).unwrap() + 1;
                let each: HashSet<&&str> = drawn[..again].iter().collect();
                assert!(each.len() == again && !each.contains(&look.paper) && (0..13).all(|n| drawn[n] == drawn[n % again]), "{}: {drawn:?}", look.id);
                let twelve: Vec<&str> = (0..12).map(|n| look.tones[n % 4][if look.outline { 2 - n / 4 % 2 } else { n / 4 }]).collect();
                if look.tones[0] != look.tones[1] {
                    assert!(drawn[..again] == twelve[..again] && again == if look.outline { 8 } else { 12 }, "{}: {again} {drawn:?}", look.id);
                }
            }
        }
    }

    /// Checks the picture of a tree without a title, a crest or a border: a box for each person that holds what is drawn of
    /// them, the boxes clear of one another, every generation in one row with the partners beside their person, and the
    /// lines. Those to the children of one couple, or of one person alone, meet each other and end above each child; they
    /// meet no line to anybody else's children, no card and no label.
    fn stands(tree: &[Unit]) {
        let (svg, size, boxes) = chart(tree);
        let (n, vb, look) = (tree.len(), viewbox(&svg), style(tree[0].1));
        assert!(boxes.len() == n && size.iter().all(|s| s.is_finite()) && !svg.contains("NaN") && !svg.contains("inf"));
        // as left, top, right and bottom, as they are drawn
        let boxes: Vec<[f64; 4]> = boxes.iter().map(|b| [b[0] + vb[0], b[1] + vb[1], b[0] + b[2] + vb[0], b[1] + b[3] + vb[1]]).collect();
        let apart = |a: &[f64; 4], b: &[f64; 4]| (a[0] - b[2]).max(b[0] - a[2]).max(a[1] - b[3]).max(b[1] - a[3]);
        for (i, a) in boxes.iter().enumerate() {
            assert!(a[0] >= vb[0] && a[1] >= vb[1] && a[2] <= vb[0] + vb[2] && a[3] <= vb[1] + vb[3], "person {i} is outside the picture");
            assert!(boxes[..i].iter().all(|b| apart(a, b) > 39.9), "person {i} is too close to another");
        }
        let (wires, cards) = svg.split_once("<g transform=\"translate(").unwrap();
        let cards: Vec<&str> = cards.split("<g transform=\"translate(").collect();
        assert_eq!(cards.len(), n);
        let (mut at, mut frames, mut words) = (vec![], vec![], vec![]);
        for (i, card) in cards.iter().enumerate() {
            let (x, y) = card.split(')').next().unwrap().split_once(',').map(|(x, y)| (x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap())).unwrap();
            let mut drawn: Vec<Vec<(f64, f64)>> = paths(card).into_iter().map(|p| p.1.into_iter().flat_map(|s| s.0).map(|(a, b)| (a + x, b + y)).collect()).collect();
            let b = boxes[i];
            assert!(drawn.iter().flatten().all(|p| p.0 > b[0] && p.0 < b[2] && p.1 > b[1] && p.1 < b[3]), "person {i} is drawn outside the box");
            // an image stands over all else of the person
            assert_eq!(card.contains("<image "), picture(&tree[i].1("image")).is_some(), "the image of person {i}");
            if card.contains("<image ") {
                let [left, top, wide, high] = placed(card);
                assert!(x + left > b[0] && y + top > b[1] && x + left + wide < b[2] && drawn.iter().flatten().all(|p| p.1 > y + top + high), "the image of person {i} is out of place");
                // or it is all there is of them, and the lines go by it as by a frame
                assert_eq!(drawn.is_empty(), tree[i].1("imageonly") == "1");
                if drawn.is_empty() {
                    drawn.push([(left, top), (left + wide, top), (left + wide, top + high), (left, top + high)].map(|p| (p.0 + x, p.1 + y)).to_vec());
                }
            }
            let foot = drawn[0].iter().map(|p| p.1).fold(f64::MIN, f64::max);
            words.push(drawn.iter().map(|d| d.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |e, p| [e[0].min(p.0), e[1].min(p.1), e[2].max(p.0), e[3].max(p.1)])).filter(|w| w[1] > foot).collect::<Vec<_>>());
            frames.push(drawn[0].clone());
            at.push((x + 100.0, y + 100.0));
        }
        let up: Vec<Option<usize>> = (0..n).map(|i| crate::symbol::over(tree, i)).collect();
        let beside: Vec<bool> = (0..n).map(|i| partner(tree, i)).collect();
        // the person whose partners and children stand with each, and the children who are to stand in a column: several, of the
        // same parents, where the parent they are listed under, else the person, else the tree has them so
        let head = |i: usize| if beside[i] { up[i].unwrap() } else { i };
        let kids = |p: usize| (0..n).filter(|&i| !beside[i] && up[i].map(head) == Some(p)).collect::<Vec<_>>();
        let way = |p: usize| [tree[up[p].unwrap()].1("layout"), tree[head(up[p].unwrap())].1("layout"), tree[0].1("flow")].into_iter().find(|w| ["horizontal", "vertical"].contains(&w.as_str()));
        let columns: Vec<bool> = (0..n).map(|p| !beside[p] && Some(kids(p)).is_some_and(|k| k.len() > 1 && k.iter().all(|&i| up[i] == up[k[0]]) && way(k[0]).as_deref() == Some("vertical"))).collect();
        // rows: a partner stands in that of the person, and all of one generation in one, or where some stand in columns all
        // the children of a couple
        let mut rows = BTreeMap::new();
        for i in 0..n {
            let who = head(i);
            let row = match up[who].map(head) {
                Some(p) if columns[p] => who.to_string(),
                Some(p) if columns.contains(&true) => format!("under {p}"),
                _ => seat(tree, who),
            };
            assert_eq!(*rows.entry(row).or_insert(at[i].1), at[i].1, "person {i} is not in the row of the generation");
        }
        for w in (0..n).filter(|&p| columns[p]).flat_map(|p| kids(p).windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>()) {
            assert!(boxes[w.1][1] > boxes[w.0][3] + 39.9, "person {} is not below person {} in the column", w.1, w.0);
        }
        for p in 0..n {
            for (k, i) in (0..n).filter(|&i| beside[i] && up[i] == Some(p)).enumerate() {
                assert!((at[i].0 > at[p].0) == (k % 2 == 0), "partner {k} of {p} is on the wrong side");
            }
        }
        // every straight piece of the lines, as a box of no width: those between partners are at the middle of the frames
        let (mut ties, mut lines) = (vec![], vec![]);
        for (_, subs) in paths(wires).into_iter().filter(|p| p.0.contains(look.line) && !p.0.contains("\"2.5\"")) {
            for w in subs.iter().flat_map(|s| s.0.windows(2)).filter(|w| w[0] != w[1]) {
                assert!(w[0].0 == w[1].0 || w[0].1 == w[1].1, "a line is askew: {w:?}");
                let piece = [w[0].0.min(w[1].0), w[0].1.min(w[1].1), w[0].0.max(w[1].0), w[0].1.max(w[1].1)];
                let between = |p: usize, i: usize| (at[i].1 - piece[1]).abs() < 0.02 && piece[0] > at[i].0.min(at[p].0) && piece[2] < at[i].0.max(at[p].0);
                let tie = piece[1] == piece[3] && (0..n).any(|i| beside[i] && between(up[i].unwrap(), i));
                if tie { &mut ties } else { &mut lines }.push(piece);
            }
        }
        assert_eq!(ties.len(), 2 * beside.iter().filter(|b| **b).count());
        for tie in &ties {
            assert!(tie[2] - tie[0] > 20.0 && words.iter().flatten().all(|w| apart(tie, w) > 2.0), "a line between partners runs through a label: {tie:?}");
            // each is drawn in halves, from the frame on either side to the middle
            assert!([tie[0] - 1.0, tie[2] + 1.0].iter().any(|&x| frames.iter().any(|f| inside(f, (x, tie[1])))), "a line between partners ends short of a frame: {tie:?}");
            for (frame, _) in frames.iter().zip(&boxes).filter(|(_, b)| apart(tie, b) < 0.0) {
                assert!((1..10).all(|k| !inside(frame, (tie[0] + (tie[2] - tie[0]) * k as f64 / 10.0, tie[1]))), "a line between partners runs through a frame");
            }
        }
        // the pieces that meet, or come nearer than lines of two groups may, are of one group
        let mut group: Vec<usize> = (0..lines.len()).collect();
        for i in 0..lines.len() {
            for j in 0..i {
                if apart(&lines[i], &lines[j]) < 25.0 && group[i] != group[j] {
                    let (from, to) = (group[i], group[j]);
                    group.iter_mut().filter(|g| **g == from).for_each(|g| *g = to);
                }
            }
        }
        let mut whose = HashMap::new();
        for i in (0..n).filter(|&i| up[i].is_some() && !beside[i]) {
            let (p, end) = (up[i].unwrap(), (at[i].0, boxes[i][1] - 5.0));
            let last = lines.iter().position(|l| l[0] == l[2] && (l[0] - end.0).abs() < 0.03 && (l[3] - end.1).abs() < 0.03).unwrap_or_else(|| panic!("no line ends above person {i}"));
            assert_eq!(*whose.entry(group[last]).or_insert(p), p, "lines to the children of two persons meet");
            let of = || lines.iter().zip(&group).filter(|l| *l.1 == group[last]).map(|l| l.0);
            let start = of().min_by(|a, b| a[1].total_cmp(&b[1])).unwrap();
            if beside[p] {
                assert!(ties.iter().any(|t| (t[1] - start[1]).abs() < 0.02 && (t[0] - start[0]).abs().min((t[2] - start[0]).abs()) < 0.02), "the line to {i} does not start between the partners");
            } else {
                assert!((start[0] - at[p].0).abs() < 0.02 && !inside(&frames[p], (start[0], start[1] + 1.0)) && start[1] < boxes[p][3] + 5.0, "the line to {i} does not start under {p}");
            }
            for line in of() {
                assert!(words.iter().flatten().all(|w| apart(line, w) > 2.0), "a line to {i} runs through a label");
                assert!(boxes.iter().enumerate().all(|(k, b)| (k == p && line == start) || apart(line, b) > -0.6), "a line to {i} runs through a card");
            }
        }
        assert_eq!(whose.len(), group.iter().collect::<HashSet<_>>().len(), "a line leads nowhere");
    }

    /// Random trees with partners of every kind, at any depths, a partner of a partner and one of nobody among them, with
    /// labels of any length and every mark and status, children in columns and collapsed persons, stand as `stands` has it.
    #[test]
    fn random_trees_stand_clear() {
        let mut throw = dice(11);
        for round in 0..150 {
            let pack = &PACKS[round % PACKS.len()];
            // every other tree has many partners, so that the lines need many levels
            let many = round % 2 == 0;
            let mut tree: Vec<(usize, String)> = vec![(0, String::new())];
            while tree.len() < 2 + round / 3 {
                let last = tree[tree.len() - 1].0;
                let depth = match throw(12) { 0 => 0, 1 => last + 1 + throw(4), k if many && k < 9 => 1 + throw(2), _ => 1 + throw(last + 1) };
                let word = ["", "", "name=Aldo", "name=Berta+of+the+Long+Valley&role=Baroness", "notes=Name+not+known&dates=2302"][throw(5)];
                let word = if throw(25) == 0 { format!("name={}&role={LONG}&notes={LONG}", "Wm".repeat(throw(30))) } else { word.into() };
                let tie = if many && throw(3) > 0 { TIES.len() - 2 + throw(2) } else { throw(TIES.len()) };
                let folk = pack.frames[throw(pack.frames.len())].0;
                tree.push((depth, format!("{word}&folk={folk}&tie={}&rank={}&status={}", TIES[tie].0, ["", "head", "heir", "regent"][throw(4)], ["", "deceased", "exiled", "uncertain"][throw(4)])));
                // the trees of every third round are as they were before there were columns
                if round % 3 > 0 {
                    let image = ["&imageonly=1", "", "&image=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAASwAAAIB", "", "", "&imageonly=1&image=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAASwAAAIB"][tree.len() % 6];
                    let more = format!("&layout={}&collapsed={}{image}", ["", "", "vertical", "horizontal"][throw(4)], ["", "", "", "", "1"][throw(5)]);
                    tree.last_mut().unwrap().1 += &more;
                }
            }
            let flow = ["", "", "vertical"][round % 3];
            let look = kit(pack.mode).looks.iter().find(|s| s.border == "none" && s.line != s.ink).unwrap();
            list(&format!("mode={}&style={}&crest=none&flow={flow}", pack.mode, look.id), &tree.iter().map(|p| (p.0, p.1.as_str())).collect::<Vec<_>>(), |tree| arrange(tree, |tree, _| stands(tree)));
        }
        for (_, tree) in SHAPES {
            list("mode=tree", tree, stands);
            list("mode=tree&flow=vertical", tree, stands);
        }
    }

    /// The largest trees, in every shape that could take long: a chain, a row, the partners of one person, and couples whose
    /// children all hang from different points.
    #[test]
    fn the_largest_trees_stand() {
        let shapes: [(&str, &dyn Fn(usize) -> (usize, &'static str)); 4] = [
            ("chain", &|i| (i, "name=Aldo")),
            ("row", &|i| (usize::from(i > 0), "name=Aldo&tie=successor")),
            ("partners", &|i| (usize::from(i > 0), "name=Aldo&tie=spouse")),
            ("couples", &|i| [(1, "name=Cuno&tie=spouse"), (2, "name=Dora")][usize::from(i % 2 == 0)]),
        ];
        for (words, at) in shapes {
            let tree: Vec<(usize, &str)> = (0..MAX_UNITS).map(at).enumerate().map(|(i, p)| (if i == 0 { 0 } else { p.0 }, p.1)).collect();
            for look in ["mode=tree", "mode=tree&flow=vertical"] {
                list(&format!("{look}&legend=1"), &tree, |tree| {
                    let started = std::time::Instant::now();
                    let size = arrange(tree, |tree, _| chart(tree).0.len()) + checks(tree).len();
                    println!("{words}, {look}: {:?}, {size} letters of SVG", started.elapsed());
                });
                list(look, &tree, stands);
            }
        }
        // a key of 500 groups and every frame, icon, mark and status there is
        let pack = &PACKS[0];
        let all: Vec<String> = (0..MAX_UNITS).map(|i| format!("name=Aldo&group=House {i}&folk={}&icon={}&rank={}&status={}", pack.frames[i % pack.frames.len()].0, pack.icons[i % pack.icons.len()].0, RANKS[i % 3], STATUSES[i % 3].0)).collect();
        list("mode=tree&legend=1", &all.iter().enumerate().map(|(i, p)| (i % 7, p.as_str())).collect::<Vec<_>>(), |tree| {
            let started = std::time::Instant::now();
            let size = arrange(tree, |tree, _| chart(tree).0.len()) + checks(tree).len();
            println!("a key of everything: {:?}, {size} letters of SVG", started.elapsed());
            assert_eq!(legend(tree, style(tree[0].1)).len(), MAX_UNITS + 1 + 3 + 3 + pack.frames.len() + pack.icons.len());
        });
    }

    /// A random tree in a preset, with everything that a key can show, as the fields of each person.
    fn mixed(throw: &mut dyn FnMut(usize) -> usize, pack: &Pack) -> Vec<(usize, HashMap<&'static str, String>)> {
        let sparse = throw(3) == 0;
        let mut tree: Vec<(usize, HashMap<&str, String>)> = vec![];
        for _ in 0..1 + throw(14) {
            let depth = tree.last().map_or(0, |last| throw(last.0 + 2));
            let mut one = |key: &'static str, ids: Vec<&str>, odds: usize| (key, if throw(if sparse { 30 } else { odds }) == 0 { ids[throw(ids.len())].to_string() } else { String::new() });
            tree.push((depth, HashMap::from([
                one("folk", pack.frames.iter().map(|f| f.0).chain(["none such"]).collect(), 3),
                one("icon", pack.icons.iter().map(|f| f.0).chain(["none such"]).collect(), 3),
                one("emblem", vec!["M0,0 L9,0 L9,9 Z", "M0,0 L9,9 L0,9 Z", "nothing drawn"], 5),
                one("emblemname", vec!["Captain", "Major"], 2),
                one("group", vec!["Brand", "BRAND", " Falk", "Lenz", "Stolz"], 2),
                one("tie", TIES.iter().map(|t| t.0).chain(["none such"]).collect(), 2),
                one("rank", RANKS.iter().copied().chain(["none such"]).collect(), 4),
                one("status", STATUSES.iter().map(|s| s.0).chain(["none such"]).collect(), 4),
                one("collapsed", vec!["1", "0"], 5),
                one("image", vec!["data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB", "nothing drawn"], 2),
                one("imageonly", vec!["1"], 2),
                one("fill", vec!["custom"], 4),
                one("colour", vec!["#c9a227", "#123456", "red"], 2),
            ])));
        }
        tree
    }

    /// Who stands beside the person above and who is hidden, read from the fields alone: a person is hidden by a collapsed
    /// one anywhere above, unless they are that one's partner.
    fn seen(tree: &[(usize, HashMap<&'static str, String>)]) -> (Vec<bool>, Vec<bool>) {
        let above = |i: usize| (0..i).rev().find(|&p| tree[p].0 < tree[i].0);
        let mut beside: Vec<bool> = vec![];
        for (i, person) in tree.iter().enumerate() {
            beside.push(["spouse", "consort"].contains(&person.1["tie"].as_str()) && above(i).is_some_and(|p| !beside[p]));
        }
        let hidden = |i: usize| std::iter::successors(above(i), |&p| above(p)).any(|p| tree[p].1["collapsed"] == "1" && !(beside[i] && above(i) == Some(p)));
        let hidden = (0..tree.len()).map(hidden).collect();
        (beside, hidden)
    }

    /// Hands `with` a random tree of `mixed`.
    fn read<T>(look: &str, tree: &[(usize, HashMap<&'static str, String>)], with: impl FnOnce(&[Unit]) -> T) -> T {
        let own: Vec<String> = tree.iter().map(|p| p.1.iter().map(|(k, v)| format!("{k}={}", v.replace('#', "%23"))).collect::<Vec<_>>().join("&")).collect();
        list(look, &tree.iter().zip(&own).map(|(p, own)| (p.0, own.as_str())).collect::<Vec<_>>(), with)
    }

    /// The pictures of a key are those of what it names, no two alike, and a custom icon is on the card and not in the key alone.
    /// Children of the same parents who are joined in different ways each have a line of their pattern, below a plain one that
    /// they share, and the lines to several partners are numbered from the first on the list, above the line.
    #[test]
    fn the_picture_says_what_the_fields_say() {
        for pack in PACKS {
            // in the order of the key; a consort has the dashed line of an adopted child
            let mut all: Vec<String> = TIES[..6].iter().map(|t| format!("tie={}", t.0)).chain(RANKS.iter().map(|r| format!("rank={r}"))).collect();
            all.extend(STATUSES.iter().map(|s| format!("status={}", s.0)).chain(pack.frames.iter().map(|f| format!("folk={}", f.0))));
            all.extend(pack.icons.iter().map(|i| format!("icon={}", i.0)).chain(["emblem=M0,0 L9,0 L9,9 Z".into()]));
            let tree: Vec<(usize, &str)> = all.iter().enumerate().map(|(i, p)| (usize::from(i > 0), p.as_str())).collect();
            list(&format!("mode={}", pack.mode), &tree, |tree| {
                let items = legend(tree, style(tree[0].1));
                assert_eq!(items.len(), pack.frames.len() + pack.icons.len() + 3 + 3 + 6 + 1);
                assert_eq!(items.iter().map(|i| &i.0).collect::<HashSet<_>>().len(), items.len(), "{}: two pictures of the key are alike", pack.mode);
                // the line of a tie, else what the card of that person shows, whatever its place and size
                let bare = |svg: &str| svg.replace(|c: char| c.is_ascii_digit() || " ,.-".contains(c), "");
                for (n, (item, person)) in items.iter().zip(tree).enumerate() {
                    let look = style(person.1);
                    let right = if n < 6 { item.0 == wire("M0,0 L72,0", look.line, TIES[n].1, look.paper) } else { bare(&render(person.1)).contains(&bare(&item.0)) };
                    assert!(right, "{}: the key has another picture for {}", pack.mode, all[n]);
                }
            });
        }
        let one = |fields: &str| list("mode=tree", &[(0, fields)], |tree| card(tree, 0));
        assert!(one("emblem=M0,0 L9,0 L9,9 Z").matches("<path").count() > one("").matches("<path").count());
        let strokes = |status: &str| one(status).matches("<path").count() - one("").matches("<path").count();
        assert_eq!([strokes("status=deceased"), strokes("status=exiled")], [1, 2], "one slash for the dead, two for the disowned");
        assert!(viewbox(&one("rank=head"))[1] < viewbox(&one(""))[1] - 30.0, "a mark stands on the frame");
        for flow in ["", "vertical"] {
            let wires = list(&format!("mode=tree&flow={flow}"), &[(0, ""), (1, "tie=adopted"), (1, "tie=natural"), (1, "tie=sworn")], |tree| chart(tree).0);
            let look = &kit("").looks[0];
            for pattern in ["solid", "dashed", "dotted", "chain"] {
                assert!(wires.contains(&wire("", look.line, pattern, look.paper)["<path d=\"".len()..]), "{flow}: no {pattern} line");
            }
        }
        let (svg, _, boxes) = list("mode=tree", &[(0, ""), (1, "tie=spouse"), (1, "tie=spouse")], chart);
        let (left, line) = (viewbox(&svg)[0] + boxes[0][0], TIE - 5.0);
        let numbers: Vec<(bool, usize)> = paths(&svg).into_iter().filter(|p| !p.0.contains("stroke")).map(|p| {
            let points: Vec<(f64, f64)> = p.1.into_iter().flat_map(|s| s.0).collect();
            assert!(points.iter().all(|p| p.1 < line), "a number stands on the line");
            (points[0].0 > left, points.len())
        }).collect();
        let digit = |t: &str| {
            let mut c = Canvas { out: String::new(), bb: [0.0; 4], ink: "#000", hand: hand(&|k: &str| if k == "mode" { "tree".into() } else { String::new() }, false), dry: false };
            c.text(t, 0.0, 0.0, 14.0, 0.0);
            c.out.matches(',').count()
        };
        assert!(digit("1") != digit("2") && numbers.contains(&(true, digit("1"))) && numbers.contains(&(false, digit("2"))), "{numbers:?}");
        let wide = |fields: &str| list("mode=tree", &[(0, fields)], |tree| chart(tree).0.split(" width=\"").nth(1).unwrap().split('"').next().unwrap().parse::<f64>().unwrap());
        assert!((wide("scale=200") / wide("scale=100") - 2.0).abs() < 0.02, "the export size of the first person");
    }

    /// The key names all that the tree shows and nothing else, each once and in order, by the names that the user gave; what
    /// is hidden is not in it, and it stands clear of the tree.
    #[test]
    fn the_key_names_what_is_shown() {
        let (mut throw, mut without) = (dice(5), 0);
        for round in 0..400 {
            let pack = &PACKS[round % PACKS.len()];
            let tree = mixed(&mut throw, pack);
            let (beside, hidden) = seen(&tree);
            let shown: Vec<usize> = (0..tree.len()).filter(|&i| !hidden[i]).collect();
            let renamed = round % 4 == 0;
            // of a person whom an image replaces the lines alone are named
            let symbols: Vec<usize> = shown.iter().copied().filter(|&i| tree[i].1["imageonly"].is_empty() || !tree[i].1["image"].starts_with("data")).collect();
            let has = |key: &str, id: &str| symbols.iter().any(|&i| tree[i].1[key] == id);
            let mut words: Vec<String> = vec![];
            for &i in &shown {
                let name = tree[i].1["group"].trim().to_string();
                if !name.is_empty() && !words.iter().any(|w| w.eq_ignore_ascii_case(&name)) {
                    words.push(name);
                }
            }
            words.retain(|w| symbols.iter().any(|&i| tree[i].1["group"].trim().eq_ignore_ascii_case(w)));
            for (id, label) in pack.ties {
                let joins = |i: usize| match tree[i].1["tie"].as_str() {
                    "spouse" | "consort" if !beside[i] => "child".to_string(),
                    "" | "none such" => "child".into(),
                    tie => tie.into(),
                };
                if shown.iter().any(|&i| (0..i).any(|p| tree[p].0 < tree[i].0) && joins(i) == *id) {
                    words.push(if renamed && *id == "child" { "Reports to".into() } else { label.to_string() });
                }
            }
            words.extend(pack.ranks.iter().filter(|r| has("rank", r.0)).map(|r| if renamed && r.0 == "head" { "Commanding officer".into() } else { r.1.to_string() }));
            words.extend(STATUSES.iter().filter(|s| has("status", s.0)).map(|s| s.1.to_string()));
            let first = |n: usize| n == 0 && (has("folk", "") || has("folk", "none such"));
            words.extend(pack.frames.iter().enumerate().filter(|(n, f)| has("folk", f.0) || first(*n)).map(|f| f.1 .1.to_string()));
            words.extend(pack.icons.iter().filter(|a| symbols.iter().any(|&i| tree[i].1["icon"] == a.0 && !tree[i].1["emblem"].starts_with('M'))).map(|a| a.1.to_string()));
            // the custom icons last, each drawing once under each name it has
            let mut known = HashSet::new();
            for (drawing, name) in symbols.iter().map(|&i| (&tree[i].1["emblem"], &tree[i].1["emblemname"])) {
                if drawing.starts_with('M') && known.insert((drawing, name)) {
                    words.push(if name.is_empty() { "Custom icon".into() } else { name.clone() });
                }
            }
            // one kind of frame or none, with or without the plain line
            let (line, frames) = (words.iter().filter(|w| *w == pack.ties[0].1).count(), words.iter().filter(|w| pack.frames.iter().any(|f| f.1 == *w)).count());
            if frames < 2 && words.len() == line + frames {
                words.clear();
                without += 1;
            }
            let look = format!("mode={}&crest=none&legend=1{}", pack.mode, if renamed { "&keynames=Child = Reports to, HEAD=Commanding officer, heir=" } else { "" });
            read(&look, &tree, |tree| {
                let whole = dyed(tree);
                arrange(tree, |list, places| {
                    let items = legend(list, style(list[0].1));
                    assert_eq!(items.iter().map(|i| i.3.as_str()).collect::<Vec<_>>(), words, "round {round}");
                    // a group has the colour in the key that its persons have in the whole tree
                    for item in &items {
                        for (_, p) in list.iter().zip(places).filter(|(u, _)| u.1("group").trim().eq_ignore_ascii_case(&item.3)) {
                            assert!(item.0.contains(&format!("fill=\"{}\" stroke=\"{}\"", whole[p[0]].0, whole[p[0]].1)), "{}", item.3);
                        }
                    }
                    assert_eq!(dyed(list), places.iter().map(|p| whole[p[0]].clone()).collect::<Vec<_>>());
                    let (svg, size, boxes) = chart(list);
                    assert!(!svg.contains("NaN") && !svg.contains("inf"));
                    let keyed = svg.split("<g transform=\"translate(").nth(list.len() + 1);
                    assert_eq!(keyed.is_some(), !words.is_empty());
                    let Some(keyed) = keyed else { return };
                    let vb = viewbox(&svg);
                    let (x, y) = keyed.split(')').next().unwrap().split_once(',').map(|(x, y)| (x.parse::<f64>().unwrap() - vb[0], y.parse::<f64>().unwrap() - vb[1])).unwrap();
                    assert!(x >= 0.0 && x < size[0] && y < size[1] - 100.0 && boxes.iter().all(|b| b[0] + b[2] < x || b[1] + b[3] + 60.0 < y || b[0] > x + 300.0), "the key stands on a person");
                });
            });
        }
        assert!((20..200).contains(&without), "{without} trees without a key");
        // a custom icon is drawn there as on the card, a drawing or an image, and is enough to call for a key
        list("mode=tree", &[(0, "emblem=M0,0 L9,0 L9,9 Z&emblemname=Captain"), (0, "emblem=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB")], |tree| {
            let items = legend(tree, style(tree[0].1));
            assert_eq!(items.iter().map(|i| (i.3.as_str(), i.1[2], i.1[3])).collect::<Vec<_>>()[1..], [("Captain", 48.0, 48.0), ("Custom icon", 72.0, 48.0)]);
            assert!(items[2].0.starts_with("<image href=\"data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB\""));
        });
        // unticked, there is none, nor where images are all there is
        list("mode=tree", ALDO, |tree| assert_eq!(chart(tree).0.matches("<g transform").count(), ALDO.len()));
        let image = "image=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB&imageonly=1";
        list("mode=tree&legend=1", &[(0, image), (1, image)], |tree| assert_eq!(chart(tree).0.matches("<g transform").count(), 2));
    }

    /// Everyone is in one place, shown or hidden, and whoever is shown leads the persons hidden under them.
    #[test]
    fn collapse_hides_whom_it_should() {
        let mut throw = dice(3);
        for round in 0..400 {
            let tree = mixed(&mut throw, &PACKS[round % PACKS.len()]);
            let hidden = seen(&tree).1;
            read("mode=tree", &tree, |units| arrange(units, |list, places| {
                assert_eq!(places.iter().map(|p| p[0]).collect::<Vec<_>>(), (0..tree.len()).filter(|&i| !hidden[i]).collect::<Vec<_>>());
                assert_eq!(list.iter().map(|u| u.0).collect::<Vec<_>>(), places.iter().map(|p| tree[p[0]].0).collect::<Vec<_>>());
                let mut all: Vec<usize> = places.concat();
                all.sort();
                assert_eq!(all, (0..tree.len()).collect::<Vec<_>>());
                for p in places {
                    let end = (p[0] + 1..tree.len()).find(|&i| tree[i].0 <= tree[p[0]].0).unwrap_or(tree.len());
                    assert!(p[1..].iter().all(|&i| hidden[i] && i > p[0] && i < end), "a person is hidden under one who is not above them");
                    assert!(p.len() == 1 || tree[p[0]].1["collapsed"] == "1");
                }
            }));
        }
        let of = |tree: &[(usize, &str)]| list("mode=tree", tree, |tree| arrange(tree, |_, places| places.to_vec()));
        assert_eq!(of(&[(0, "collapsed=1"), (1, "tie=spouse"), (2, ""), (3, ""), (1, "")]), [vec![0, 2, 3, 4], vec![1]]);
        assert_eq!(of(&[(0, ""), (1, "tie=spouse&collapsed=1"), (2, ""), (3, ""), (1, "")]), [vec![0], vec![1, 2, 3], vec![4]]);
        // the name of the tree's file counts the hidden persons, as the file holds them too
        let named = |tree: &[(usize, &str)]| list("mode=tree&title=Aldo", tree, |tree| arrange(tree, |list, _| describe_chart(list)));
        assert_eq!(named(&[(0, "collapsed=1"), (1, ""), (2, ""), (0, "units=9")]), "Aldo: family tree, 4 persons");
        // a group that is first named by a hidden person keeps its colour, and the one after it too
        list("mode=tree", &[(0, "collapsed=1"), (1, "group=Brand&fill=custom&colour=%23c9a227"), (0, "group=Falk"), (0, "group=Brand")], |tree| {
            let whole = dyed(tree);
            arrange(tree, |list, _| assert_eq!(dyed(list), [&whole[0], &whole[2], &whole[3]].map(Clone::clone)));
        });
    }

    /// Each issue is listed once, in one sentence, and a sound tree lists none.
    #[test]
    fn issues_are_listed() {
        let (many, name) = ((0..25).map(|n| format!("name=N{n}&group=G{n}")).collect::<Vec<_>>(), "A".repeat(60));
        for (look, tree, issues) in ISSUES {
            assert_eq!(list(look, tree, checks), *issues, "{look} {tree:?}");
        }
        for (_, tree) in SHAPES.iter().filter(|s| !s.0.starts_with("Several top")) {
            for pack in PACKS {
                assert_eq!(list(&format!("mode={}&keynames=child=Reports to, Head = Commanding officer", pack.mode), tree, checks), [""; 0]);
            }
        }
        // twelve colours for 25 groups: one sentence for each colour, not for each group
        let issues = list("mode=tree", &many.iter().map(|g| (0, g.as_str())).collect::<Vec<_>>(), checks);
        assert!(issues.len() == 12 && issues[0] == "G0, G12 and G24 have the same colour." && issues[1] == "G1 and G13 have the same colour.");
        let issues = list("mode=tree&style=mono", &many.iter().map(|g| (0, g.as_str())).collect::<Vec<_>>(), checks);
        assert!(issues.len() == 2 && issues[0] == "G0, G2 and 11 more groups have the same colour.", "{issues:?}");
        let issues = list(&format!("mode=tree&keynames={}", "x=1,y=2,".repeat(3000) + "z,z , w w=,"), &[(0, "")], checks);
        assert_eq!(issues, ["Names in the key: \"x\", \"y\" and 2 more entries aren't lines or marks."]);
        assert_eq!(list("mode=tree", &[(0, ""), (0, &format!("name={name}&tie=spouse"))], checks), [format!("{}\u{2026}: a partner can't be at the top of the tree. This person is drawn as a top person.", "A".repeat(47))]);
    }

    /// Trees with issues, as the settings, the persons and the sentences.
    #[rustfmt::skip]
    const ISSUES: &[(&str, &[(usize, &str)], &[&str])] = &[
        ("mode=tree", &[(0, "name=Aldo"), (0, "name=Berta&tie=spouse")], &["Berta: a partner can't be at the top of the tree. This person is drawn as a top person."]),
        ("mode=tree", &[(0, "name=Aldo"), (1, "name=Berta&tie=spouse"), (2, "role=Baron&tie=consort")], &["Baron: a partner can't be under another partner. This person is drawn as a child."]),
        ("mode=tree", &[(0, "name=Aldo&group=Brand&fill=custom&colour=%23c9a227"), (1, "group=brand&fill=custom&colour=%23a0c0e0"), (1, "group=Brand&fill=custom&colour=%23C9A227")], &["Brand: 2 different custom colours in one group. The first one on the tree is used."]),
        ("mode=tree", &[(0, "name=Aldo&group=Brand&fill=custom&colour=%23c9a227"), (1, "group=Falk&fill=custom&colour=%23c9a227")], &["Brand and Falk have the same colour."]),
        ("mode=tree&style=mono", &[(0, "group=Brand"), (1, "group=Falk"), (1, "group=Lenz")], &["Brand and Lenz have the same colour."]),
        ("mode=tree&style=ranger", &[(0, "name=Aldo&fill=custom&colour=%23f0e080"), (1, "group=Falk&fill=custom&colour=%23f0e080"), (1, "group=Falk")], &[
            "Aldo: this person is in no group, but has the colour of Falk.", "Falk: the custom colour is too faint on the background (contrast 1.1:1, needs 3:1).", "Aldo: the custom colour is too faint on the background (contrast 1.1:1, needs 3:1)."]),
        ("mode=tree-40k&style=krieg", &[(0, "name=Aldo&icon=command&fill=custom&colour=%236b6860"), (1, "group=Falk&fill=custom&colour=%236b6858"), (1, "group=Falk&icon=command"), (1, "fill=custom&colour=%236b6860")], &[
            "Falk: the icon is too faint on the custom colour (contrast 2.8:1, needs 3:1).", "Aldo: the icon is too faint on the custom colour (contrast 2.8:1, needs 3:1)."]),
        // what an image replaces cannot be seen, but the rest of the group can
        ("mode=tree", &[(0, "group=Brand&fill=custom&colour=%23c9a227&image=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB&imageonly=1"), (1, "group=Falk&fill=custom&colour=%23c9a227")], &[]),
        ("mode=tree&style=ranger", &[(0, "fill=custom&colour=%23f0e080&image=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB&imageonly=1")], &[]),
        ("mode=tree-40k&style=krieg", &[(0, "group=Falk&fill=custom&colour=%236b6858"), (1, "group=Falk&icon=command&image=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB&imageonly=1")], &[]),
        ("mode=tree&style=ranger", &[(0, "group=Falk&fill=custom&colour=%23f0e080&image=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB&imageonly=1"), (1, "group=Falk")], &["Falk: the custom colour is too faint on the background (contrast 1.1:1, needs 3:1)."]),
        ("mode=tree&keynames=foster=Foster child, adopted=Ward", &[(0, "name=Aldo")], &["Names in the key: \"foster\" isn't a line or a mark."]),
    ];

    /// The words for a person tell what their card shows, in the preset's terms or the user's, and a name that is cut says so.
    #[test]
    fn a_person_in_words() {
        let of = |fields: &str| list(fields, &[(0, "")], |tree| (called(tree[0].1), describe(tree[0].1)));
        let person = "name=Aldo&role=Baron%0Aof+Brandt&dates=2302 to 2379&status=deceased&rank=head&group=Brand";
        assert_eq!(of(&format!("mode=tree&{person}")).1, "Aldo, Baron of Brandt, 2302 to 2379, Deceased, Head of the house or clan, House or clan: Brand");
        assert_eq!(of(&format!("mode=tree-40k&{person}")).1, "Aldo, Baron of Brandt, 2302 to 2379, Deceased, Head of the house or dynasty, House or dynasty: Brand");
        assert_eq!(of(&format!("mode=tree-free&keynames=head=Commanding officer&{person}")).1, "Aldo, Baron of Brandt, 2302 to 2379, Deceased, Commanding officer, Group: Brand");
        assert_eq!(of("mode=tree&role=Baron"), ("Baron".into(), "Baron".into()));
        assert_eq!(of("mode=tree&rank=heir&name= "), ("Unnamed person".into(), "Unnamed person, Heir".into()));
        assert_eq!(of("mode=tree&name=Aldo&icon=thane&group=Brand&notes=Lost%0Aat+sea").1, "Aldo, Thane, House or clan: Brand, Lost at sea");
        assert_eq!(of("mode=tree&name=Aldo&icon=thane&emblem=M0,0 L9,9 L0,9 Z").1, "Aldo");
        assert_eq!(of("mode=tree&name=Aldo&icon=thane&emblem=M0,0 L9,9 L0,9 Z&emblemname=Crest of Brandt").1, "Aldo, Crest of Brandt");
        let long = |n: usize| of(&format!("mode=tree&name={}", "a".repeat(n))).0;
        assert_eq!((long(48), long(49)), ("a".repeat(48), "a".repeat(47) + "\u{2026}"));
    }

    /// A tree with far more text than a picture can hold draws a line's worth of each label.
    #[test]
    fn a_crowded_tree_cuts_its_labels() {
        let text = ".".repeat(MAX_LABEL);
        let get = |k: &str| if LABELS.iter().any(|l| l.0 == k) { text.clone() } else if k == "mode" { "tree".into() } else { String::new() };
        let letters = |n: usize| {
            let tree: Vec<Unit> = (0..n).map(|i| (usize::from(i > 0), &get as _)).collect();
            paths(&chart(&tree).0).iter().filter(|p| !p.0.contains("stroke") && !p.0.contains("evenodd")).map(|p| p.1.len()).sum::<usize>()
        };
        assert_eq!(letters(50), 50 * LABELS.len() * MAX_LABEL);
        assert_eq!(letters(MAX_UNITS), MAX_UNITS * LABELS.len() * MAX_TEXT);
        // and says so
        let said = |n: usize| checks(&(0..n).map(|i| (usize::from(i > 0), &get as _)).collect::<Vec<Unit>>());
        assert_eq!((said(50), said(MAX_UNITS)), (vec![], vec!["This tree has too much text. Labels are cut to 48 characters.".to_string()]));
    }

    /// A gallery's heading.
    fn head(words: &str) -> String {
        format!("<h2>{words}</h2>")
    }

    /// `cargo test gallery -- --ignored` writes target/tree-gallery.html: cards with every mark and status, frames and icons,
    /// short and long labels, and trees of every shape, in the themes of the three presets, to look over after a change.
    #[test]
    #[ignore]
    fn gallery_of_trees() {
        let mut html = String::from("<!doctype html><meta charset=utf-8><style>body{margin:12px;background:#8c8c8c;display:flex;flex-wrap:wrap;gap:10px;align-items:flex-start;font:14px sans-serif}h1,h2{flex-basis:100%;margin:12px 0 0;font-size:22px}h2{font-size:15px}</style>");
        let picture = |look: &str, tree: &[(usize, &str)]| list(look, tree, |tree| crate::symbol::dress(&chart(tree).0, tree[0].1));
        for pack in PACKS {
            let (frames, icons) = (pack.frames, pack.icons);
            let folk = |n: usize| frames[n % frames.len()].0;
            let icon = |n: usize| icons[n % icons.len()].0;
            // a person of a small house, by number, so that every preset draws the same people in the frames and icons it has
            let who = |n: usize, more: &str| format!("folk={}&icon={}&{more}", folk(n / 3), icon(n));
            let own = |tree: &[(usize, &str)]| tree.iter().enumerate().map(|(n, p)| (p.0, who(n, p.1))).collect::<Vec<_>>();
            let draw = |look: &str, tree: &[(usize, &str)]| {
                let tree = own(tree);
                picture(&format!("mode={}&{look}", pack.mode), &tree.iter().map(|p| (p.0, p.1.as_str())).collect::<Vec<_>>())
            };
            html += &format!("<h1>{}</h1>", pack.label);
            for style in kit(pack.mode).looks {
                html += &head(&format!("{}: no group, twelve groups, a group with a custom colour", style.label));
                let cards: Vec<String> = (0..14).map(|n| format!("name={}&role=Thane&group={}{}", ["No group", "Group"][n.min(1)], if n == 0 { String::new() } else { n.to_string() }, if n == 13 { "&fill=custom&colour=%23c9a227" } else { "" })).collect();
                html += &draw(&format!("style={}&crest=none&scale=50", style.id), &cards.iter().map(|c| (0, c.as_str())).collect::<Vec<_>>());
            }
            html += &head("Marks and statuses, at the size of a page and at full size");
            let cards: Vec<String> = [""].iter().chain(RANKS).flat_map(|rank| ["", "deceased", "exiled", "uncertain"].map(|status| format!("rank={rank}&status={status}&name=Aldo Brand&role=Baron&dates=2302 to 2379&group=House Brand"))).collect();
            for scale in ["50", "100"] {
                html += &draw(&format!("crest=none&scale={scale}"), &cards[..if scale == "50" { 16 } else { 8 }].iter().map(|c| (0, c.as_str())).collect::<Vec<_>>());
            }
            html += &head("Every frame, with a status");
            let cards: Vec<String> = frames.iter().enumerate().map(|(n, f)| format!("folk={}&icon={}&name={}&group={}&status={}&rank={}", f.0, icon(n), f.1, n / 4, ["", "uncertain", "deceased", "exiled"][n % 4], ["head", "heir", "regent"][n % 3])).collect();
            html += &picture(&format!("mode={}&crest=none&scale=60", pack.mode), &cards.iter().map(|c| (0, c.as_str())).collect::<Vec<_>>());
            html += &head("Short and long labels, side by side");
            let long = format!("name={LONG}&role={LONG}&dates={LONG}&notes={LONG}");
            for lettering in kit(pack.mode).letterings {
                html += &draw(&format!("lettering={}&crest=none&scale=60", lettering.0), &[(0, "name=Ada"), (0, "name=Margravine Konstanze von und zu Hohenschwangau-Tiefenbach&role=Keeper of the Northern Gate and Warden of the Three Passes&dates=2302 to 2379 IC&notes=Died in the winter siege"), (0, &long), (0, &format!("name={}&notes=Bay 7%0ABay 9", "Wmwm".repeat(12))), (0, "notes=Name not known"), (0, "")]);
            }
            for (words, tree) in SHAPES {
                html += &head(words);
                html += &draw("title=House Brand&footer=Stone remembers&scale=60&legend=1", tree);
            }
            for (words, tree) in SHAPES.iter().filter(|s| s.1.len() > 4) {
                html += &head(&format!("{words}, in columns"));
                html += &draw("flow=vertical&crest=none&scale=50&legend=1", tree);
            }
            html += &head("Collapsed: Cuno, who has a partner; then Berta, a partner; then all but Aldo and Berta. Lines and marks renamed in the key");
            for (cut, more) in [(2, ""), (1, ""), (0, "&keynames=child=Reports to, sworn=Household guard, head=Commanding officer")] {
                let tree: Vec<(usize, String)> = SHAPES[0].1.iter().enumerate().map(|(n, p)| (p.0, format!("{}&collapsed={}", p.1, u8::from(n == cut)))).collect();
                let tree: Vec<(usize, &str)> = tree.iter().map(|p| (p.0, p.1.as_str())).collect();
                html += &list(&format!("mode={}&crest=none&scale=50&legend=1{more}", pack.mode), &tree, |tree| arrange(tree, |tree, _| crate::symbol::dress(&chart(tree).0, tree[0].1)));
            }
            for style in kit(pack.mode).looks {
                html += &head(style.label);
                html += &draw(&format!("style={}&title=House Brand&scale=50&legend=1", style.id), SHAPES[0].1);
            }
        }
        html += "<h1>Issues</h1>";
        for (look, tree, issues) in ISSUES {
            html += &head(&esc(&issues.join(" ")));
            html += &picture(&format!("{look}&scale=60&legend=1"), tree);
        }
        std::fs::create_dir_all("target").unwrap();
        std::fs::write("target/tree-gallery.html", html).unwrap();
    }
}
