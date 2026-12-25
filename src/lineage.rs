//! The Family tree tab: draws one person and a tree of persons, and checks the tree. String work as in `symbol`, from the
//! parts that a unit symbol is drawn from, so `cargo test` checks it natively.
//!
//! A tree is the list a unit chart keeps: each person as a depth and the form's fields, ahead of those under them. Who
//! belongs to whom is the order of that list and the `tie` of each person, and nothing else.

use crate::art::{self, Art, Frame};
use crate::imperial;
use crate::packs::{pack, Pack, PACKS};
use crate::symbol::{broken, contrast, crowded, dashes, decorate, document, esc, hand, hex, kit, layout, named, points, round, scale, span, style, tips, wire, Canvas, Unit, DROP, MAX_LABEL, MAX_TEXT, WRAP};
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
    let tables = [kit(mode).frames, &imperial::APP6[..], other];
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

/// What the page calls a person: by name, or by title.
pub fn called(get: &dyn Fn(&str) -> String) -> String {
    let field = |k: &str| get(k).trim().chars().take(MAX_TEXT).collect::<String>();
    [field("name"), field("role"), "Unnamed person".into()].into_iter().find(|t| !t.is_empty()).unwrap_or_default()
}

/// A person in words: the title of their picture and the name of its file.
pub fn describe(get: &dyn Fn(&str) -> String) -> String {
    called(get)
}

/// What the target of person `i` says after that: "generation 3", "partner of Aldo".
pub fn seat(units: &[Unit], i: usize) -> String {
    let (up, beside) = family(&units[..=i]);
    match up[i] {
        Some(p) if beside[i] => format!("partner of {}", called(units[p].1)),
        _ => format!("generation {}", std::iter::successors(Some(i), |&p| up[p]).filter(|&p| !beside[p]).count()),
    }
}

/// The tree in words: the title of its picture and the name of its files.
pub fn describe_chart(units: &[Unit]) -> String {
    let title = units[0].1("title").trim().chars().take(MAX_TEXT).collect::<String>();
    let name = if title.is_empty() { called(units[0].1) } else { title };
    format!("{name}: family tree, {} {}", units.len(), if units.len() == 1 { "person" } else { "persons" })
}

/// The fill and the ink of every person's frame. A group has the custom colour of the first person in it who gives one, else
/// the next of the look's twelve: its four tones in the light shade, then the medium, then the dark. A person with no group
/// has a custom colour or no fill. A look that draws outlines only draws them in that colour: in the dark shade, then the
/// medium, as an outline in the light one cannot be seen on its paper.
fn dyed(units: &[Unit]) -> Vec<(String, String)> {
    let look = style(units[0].1);
    let own = |get: &dyn Fn(&str) -> String| Some(get("colour")).filter(|c| get("fill") == "custom" && hex(c).is_some());
    let (mut known, mut colours) = (HashMap::new(), Vec::<Option<String>>::new());
    let mut join = |unit: &Unit| {
        let next = known.len();
        let group = *known.entry(named(unit.1, "group")?.to_lowercase()).or_insert(next);
        if group == next {
            colours.push(None);
        }
        colours[group] = colours[group].take().or_else(|| own(unit.1));
        Some(group)
    };
    let groups: Vec<Option<usize>> = units.iter().map(&mut join).collect();
    let tone = |group: usize| look.tones[group % 4][if look.outline { 2 - group / 4 % 2 } else { group / 4 % 3 }].to_string();
    let colour = |(unit, group): (&Unit, Option<usize>)| match group.map_or_else(|| own(unit.1), |g| Some(colours[g].clone().unwrap_or_else(|| tone(g)))) {
        Some(colour) if look.outline => ("none".into(), colour),
        Some(colour) => (colour, look.ink.into()),
        None => ("none".into(), look.ink.into()),
    };
    units.iter().zip(groups).map(colour).collect()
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
    let (mode, status, rank, look) = (get("mode"), get("status"), get("rank"), style(get));
    let frame = frame(&mode, &get("folk"));
    let pts = points(frame.d);
    let [x0, y0, x1, y1] = pts.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]);
    let mut c = Canvas { out: String::new(), bb: [x0, y0, x1, y1], ink, hand: hand(get, false), dry: false };
    // a frame cut with gaps has no closed outline to fill, so it is filled across them, as a unit's is
    if !frame.d.contains('Z') {
        let whole = c.place(&format!("{} Z", frame.d.replace(" M", " L")), 1.0, 0.0, 0.0, 0.0);
        let _ = write!(c.out, "<path d=\"{whole}\" fill=\"{fill}\"/>");
    }
    let (d, dash) = (c.place(frame.d, 1.0, 0.0, 0.0, 2.5), if status == "uncertain" { dashes(&pts) } else { String::new() });
    let _ = write!(c.out, "<path d=\"{d}\" fill=\"{fill}\" stroke=\"{ink}\" stroke-width=\"5\"{dash}/>");
    for (x, y) in tips(&pts, 5.0) {
        c.bb = [c.bb[0].min(x), c.bb[1].min(y), c.bb[2].max(x), c.bb[3].max(y)];
    }
    let (x, y) = (100.0, 100.0 + frame.dy);
    // on a fill too dark or too light for the ink, the icon is in the colour of the paper if that shows better
    if fill != "none" && contrast(ink, fill) < contrast(look.paper, fill).min(3.0) {
        c.ink = look.paper;
    }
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
/// `symbol::arrange`.
pub fn arrange<T>(units: &[Unit], with: impl FnOnce(&[Unit], &[Vec<usize>]) -> T) -> T {
    with(units, &(0..units.len()).map(|i| vec![i]).collect::<Vec<_>>())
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
const STEP: f64 = 18.0;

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

/// The picture, its size and one box for each person, as `symbol::chart`.
pub fn chart(units: &[Unit]) -> (String, [f64; 2], Vec<[f64; 4]>) {
    let top = units[0].1;
    let look = style(top);
    // in a tree with too much text, every label is cut to what one line is drawn with
    let most = if crowded(units, &LABELS.map(|l| l.0)) { MAX_TEXT } else { MAX_LABEL };
    let cards: Vec<Card> = units.iter().zip(dyed(units)).map(|(u, dye)| draw(u.1, &dye, most)).collect();
    let blocks = blocks(units, &cards);
    let mut shapes: Vec<(usize, [f64; 4])> = blocks.iter().map(|b| (b.depth, b.area)).collect();
    // laid out twice: which levels the lines need shows once everybody has a place to the left and right, and a block with no
    // room for its levels in the ground under it is then made taller, which moves nobody to the left or right
    let (mut spots, mut turns) = (vec![], vec![]);
    let mut at = vec![(0.0, 0.0); units.len()];
    for _ in 0..2 {
        spots = layout(&shapes, &vec![0; blocks.len()]);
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
    let mut lines = vec![String::new(); TIES.len()];
    let mut c = Canvas { out: String::new(), bb: [0.0; 4], ink: look.ink, hand: hand(top, false), dry: false };
    for ((block, spot), turns) in blocks.iter().zip(&spots).zip(&turns) {
        let head = heads.get(&(spot.3 .0, spot.3 .1 + 1)).copied().unwrap_or_default();
        let deepest = turns.iter().max().copied().unwrap_or(0);
        for (((x, y), under), turn) in block.broods.iter().zip(turns) {
            let (x, y, turn) = (round(spot.0 + x), round(spot.1 + y), round(head - FALL - (deepest - turn) as f64 * STEP));
            // a partner of a partner is drawn as a child, and so is the line to them
            let ties = under.iter().map(|&j| Some(tie(units[j].1)).filter(|&k| !TIES[k].2).unwrap_or(0));
            let ends: Vec<(usize, f64, f64)> = under.iter().zip(ties).map(|(&j, tie)| (tie, round(at[j].0 + 100.0), round(boxes[j][1] - 5.0))).collect();
            // children who are all joined alike have the whole line in its pattern; others share a plain one, and only what
            // leads from that to each child is in the pattern of the child. What they share is drawn to the first and to the
            // last and not to each: a long row would draw it hundreds of times
            let shared = if ends.iter().all(|e| e.0 == ends[0].0) { ends[0].0 } else { 0 };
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
    // with a little more ground at the foot than the boxes keep: a seal pressed on the border reaches that far up
    let bb = boxes.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |m, b| [m[0].min(b[0]), m[1].min(b[1]), m[2].max(b[0] + b[2]), m[3].max(b[1] + b[3] + 10.0)]);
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
pub fn checks(_units: &[Unit]) -> Vec<String> {
    vec![]
}

/// The names of the tree's groups, each once: what the group field suggests.
pub fn groups(units: &[Unit]) -> Vec<String> {
    let mut known = HashSet::new();
    units.iter().filter_map(|u| named(u.1, "group")).filter(|g| known.insert(g.to_lowercase())).collect()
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
    use crate::symbol::tests::{check, dice, inside, paths, LONG};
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
                    seen.insert(svg);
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
        let person = ["name", "role", "dates", "notes", "folk", "icon", "emblem", "status", "rank", "tie", "group", "fill", "colour", "layout", "collapsed", "scale"];
        for key in person.into_iter().chain(["mode", "style", "title", "flow", "lettering", "crest", "crestown", "footer", "legend", "keynames"]) {
            for value in values {
                for pack in PACKS {
                    let get = |k: &str| match k {
                        _ if k == key => value.to_string(),
                        "mode" => pack.mode.into(),
                        "fill" => "custom".into(),
                        "crest" => "own".into(),
                        "legend" => "1".into(),
                        _ => String::new(),
                    };
                    let tree: [Unit; 4] = [(0, &get), (1, &get), (7, &get), (2, &get)];
                    let (svg, size, boxes) = chart(&tree);
                    assert!(boxes.len() == 4 && size[0] < 9000.0 && size[1] < 9000.0, "{key}: text is capped: {size:?}");
                    check(&render(&get));
                    checks(&tree);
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
        // in a look of outlines, the colour is the outline's
        let ranger = kit("").looks.iter().find(|s| s.outline).unwrap();
        let (dyes, _) = fills(&format!("mode=tree&style={}", ranger.id));
        assert!(dyes.iter().all(|d| d.0 == "none"));
        assert_eq!(dyes.iter().map(|d| d.1.as_str()).collect::<Vec<_>>(), [ranger.tones[0][2], "#abcdef", ranger.tones[0][2], ranger.ink, "#123456", "#abcdef", "#abcdef", ranger.tones[2][2]]);
        // twelve in all, and then from the first again
        let many: Vec<String> = (0..13).map(|n| format!("group={n}")).collect();
        let dyes = list("mode=tree", &many.iter().map(|g| (0, g.as_str())).collect::<Vec<_>>(), dyed);
        assert!(dyes[..12].iter().map(|d| &d.0).collect::<HashSet<_>>().len() == 12 && dyes[12] == dyes[0]);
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
            let drawn: Vec<Vec<(f64, f64)>> = paths(card).into_iter().map(|p| p.1.into_iter().flat_map(|s| s.0).map(|(a, b)| (a + x, b + y)).collect()).collect();
            let b = boxes[i];
            assert!(drawn.iter().flatten().all(|p| p.0 > b[0] && p.0 < b[2] && p.1 > b[1] && p.1 < b[3]), "person {i} is drawn outside the box");
            let foot = drawn[0].iter().map(|p| p.1).fold(f64::MIN, f64::max);
            words.push(drawn.iter().map(|d| d.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |e, p| [e[0].min(p.0), e[1].min(p.1), e[2].max(p.0), e[3].max(p.1)])).filter(|w| w[1] > foot).collect::<Vec<_>>());
            frames.push(drawn[0].clone());
            at.push((x + 100.0, y + 100.0));
        }
        let up: Vec<Option<usize>> = (0..n).map(|i| crate::symbol::over(tree, i)).collect();
        let beside: Vec<bool> = (0..n).map(|i| partner(tree, i)).collect();
        // rows: a partner stands in that of the person, and all of one generation in one
        let mut rows = BTreeMap::new();
        for i in 0..n {
            let who = if beside[i] { up[i].unwrap() } else { i };
            assert_eq!(*rows.entry(seat(tree, who)).or_insert(at[i].1), at[i].1, "person {i} is not in the row of the generation");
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
                let tie = piece[1] == piece[3] && rows.values().any(|y| (y - piece[1]).abs() < 0.02);
                if tie { &mut ties } else { &mut lines }.push(piece);
            }
        }
        assert_eq!(ties.len(), 2 * beside.iter().filter(|b| **b).count());
        for tie in &ties {
            assert!(tie[2] - tie[0] > 20.0 && words.iter().flatten().all(|w| apart(tie, w) > 2.0), "a line between partners runs through a label: {tie:?}");
            for (frame, _) in frames.iter().zip(&boxes).filter(|(_, b)| apart(tie, b) < 0.0) {
                assert!((1..10).all(|k| !inside(frame, (tie[0] + (tie[2] - tie[0]) * k as f64 / 10.0, tie[1]))), "a line between partners runs through a frame");
            }
        }
        // the pieces that meet, or come nearer than lines of two groups may, are of one group
        let mut group: Vec<usize> = (0..lines.len()).collect();
        for i in 0..lines.len() {
            for j in 0..i {
                if apart(&lines[i], &lines[j]) < 15.0 && group[i] != group[j] {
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
                assert!((start[0] - at[p].0).abs() < 0.02 && !inside(&frames[p], (start[0], start[1] + 1.0)), "the line to {i} does not start under {p}");
            }
            for line in of() {
                assert!(words.iter().flatten().all(|w| apart(line, w) > 2.0), "a line to {i} runs through a label");
                assert!(boxes.iter().enumerate().all(|(k, b)| (k == p && line == start) || apart(line, b) > -0.6), "a line to {i} runs through a card");
            }
        }
        assert_eq!(whose.len(), group.iter().collect::<HashSet<_>>().len(), "a line leads nowhere");
    }

    /// Random trees with partners of every kind, at any depths, a partner of a partner and one of nobody among them, with
    /// labels of any length and every mark and status, stand as `stands` has it.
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
            }
            let look = kit(pack.mode).looks.iter().find(|s| s.border == "none" && s.line != s.ink).unwrap();
            list(&format!("mode={}&style={}&crest=none", pack.mode, look.id), &tree.iter().map(|p| (p.0, p.1.as_str())).collect::<Vec<_>>(), stands);
        }
        for (_, tree) in SHAPES {
            list("mode=tree", tree, stands);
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
            list("mode=tree", &tree, |tree| {
                let started = std::time::Instant::now();
                let size = chart(tree).0.len();
                println!("{words}: {:?}, {size} letters of SVG", started.elapsed());
                stands(tree);
            });
        }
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
                html += &draw("title=House Brand&footer=Stone remembers&scale=60", tree);
            }
            for style in kit(pack.mode).looks {
                html += &head(style.label);
                html += &draw(&format!("style={}&title=House Brand&scale=50", style.id), SHAPES[0].1);
            }
        }
        std::fs::create_dir_all("target").unwrap();
        std::fs::write("target/tree-gallery.html", html).unwrap();
    }
}
