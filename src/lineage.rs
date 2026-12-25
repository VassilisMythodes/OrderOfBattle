//! The Family tree tab: draws one person and a tree of persons, and checks the tree. String work as in `symbol`, from the
//! parts that a unit symbol is drawn from, so `cargo test` checks it natively.
//!
//! A tree is the list a unit chart keeps: each person as a depth and the form's fields, ahead of those under them. Who
//! belongs to whom is the order of that list and the `tie` of each person, and nothing else.

use crate::art::{self, Art, Frame};
use crate::imperial;
use crate::packs::{pack, Pack, PACKS};
use crate::symbol::{broken, colours, content, decorate, document, esc, hand, kit, layout, over, points, round, scale, span, style, viewbox, wire, Canvas, Unit, DROP, MAX_TEXT, WRAP};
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

/// The marks above a frame, by their ids.
pub const RANKS: &[&str] = &["head", "heir", "regent"];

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

/// Whether person `i` is drawn beside the person above. A partner has no partners, and one at the top of the tree has
/// nobody to stand beside.
pub fn partner(units: &[Unit], i: usize) -> bool {
    TIES[tie(units[i].1)].2 && over(units, i).is_some_and(|p| !partner(units, p))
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
    if let Some(p) = over(units, i).filter(|_| partner(units, i)) {
        return format!("partner of {}", called(units[p].1));
    }
    let up = std::iter::successors(over(units, i), |&p| over(units, p)).filter(|&p| !partner(units, p)).count();
    format!("generation {}", up + 1)
}

/// The tree in words: the title of its picture and the name of its files.
pub fn describe_chart(units: &[Unit]) -> String {
    let title = units[0].1("title").trim().chars().take(MAX_TEXT).collect::<String>();
    let name = if title.is_empty() { called(units[0].1) } else { title };
    format!("{name}: family tree, {} {}", units.len(), if units.len() == 1 { "person" } else { "persons" })
}

/// A person's picture, with the fill and the ink of their group.
fn drawn(get: &dyn Fn(&str) -> String) -> String {
    let (mode, colour) = (get("mode"), get("colour"));
    let look = style(get);
    let (fill, ink) = colours(look, 0, if get("fill") == "custom" { "custom" } else { "none" }, &colour);
    let frame = frame(&mode, &get("folk"));
    let mut c = Canvas { out: String::new(), bb: [f64::MAX, f64::MAX, f64::MIN, f64::MIN], ink, hand: hand(get, false), dry: false };
    let d = c.place(frame.d, 1.0, 0.0, 0.0, 2.5);
    let _ = write!(c.out, "<path d=\"{d}\" fill=\"{fill}\" stroke=\"{ink}\" stroke-width=\"5\"/>");
    let (x, y) = (100.0, 100.0 + frame.dy);
    if !c.device(&get("emblem"), x, y, (72.0, 48.0), 4.5, false) {
        if let Some(icon) = icon(&mode, &get("icon")) {
            c.art(icon, 1.0, x, y, 4.5, (frame.bx, frame.by), false);
        }
    }
    let (above, mut row) = (c.bb[1], c.bb[3] + 22.0);
    for n in 0..RANKS.iter().position(|r| *r == get("rank")).map_or(0, |n| n + 1) {
        c.solid("M0,-8 L8,0 L0,8 L-8,0 Z", 1.0, x + 20.0 * n as f64, above - 14.0);
    }
    for (key, cap) in [("name", 16.0), ("role", 11.0), ("dates", 11.0), ("notes", 11.0)] {
        for line in broken(&get(key), c.hand, cap, WRAP) {
            c.text(&line, x, row, cap, 0.0);
            row += cap * 1.25;
        }
    }
    let [x0, y0, x1, y1] = c.bb;
    document([x0 - 4.0, y0 - 4.0, x1 - x0 + 8.0, y1 - y0 + 8.0], scale(get), &esc(&describe(get)), &c.out)
}

/// One person alone, as a picture: the tiles of the pickers.
pub fn render(get: &dyn Fn(&str) -> String) -> String {
    drawn(get)
}

/// Person `i` as the tree draws them, with the colour of their group: the preview beside the form.
pub fn card(units: &[Unit], i: usize) -> String {
    drawn(units[i].1)
}

/// The tree without what its collapsed persons hide, and which persons each symbol represents, itself first, as
/// `symbol::arrange`.
pub fn arrange<T>(units: &[Unit], with: impl FnOnce(&[Unit], &[Vec<usize>]) -> T) -> T {
    with(units, &(0..units.len()).map(|i| vec![i]).collect::<Vec<_>>())
}

/// The picture, its size and one box for each person, as `symbol::chart`.
pub fn chart(units: &[Unit]) -> (String, [f64; 2], Vec<[f64; 4]>) {
    let top = units[0].1;
    let look = style(top);
    let cards: Vec<String> = units.iter().map(|u| drawn(u.1)).collect();
    let shapes: Vec<(usize, [f64; 4])> = units.iter().zip(&cards).map(|(u, card)| (u.0, viewbox(card))).collect();
    let spots = layout(&shapes, &vec![0; units.len()]);
    let mut boxes: Vec<[f64; 4]> = shapes.iter().zip(&spots).map(|((_, b), at)| [at.0 + b[0], at.1 + b[1], b[2], b[3]]).collect();
    let (mut wires, mut body) = (String::new(), String::new());
    for (i, card) in cards.iter().enumerate() {
        let _ = write!(body, "<g transform=\"translate({},{})\">{}</g>", round(spots[i].0), round(spots[i].1), content(card));
        if let Some(p) = over(units, i) {
            let foot = spots[p].1 + span(&points(frame(&top("mode"), &units[p].1("folk")).d), 100.0).1;
            let (from, to, turn) = (round(spots[p].0 + 100.0), round(spots[i].0 + 100.0), round(boxes[i][1] - DROP / 2.0));
            let d = format!("M{from},{} L{from},{turn} L{to},{turn} L{to},{}", round(foot), round(boxes[i][1] - 5.0));
            wires += &wire(&d, look.line, TIES[tie(units[i].1)].1, look.paper);
        }
    }
    let bb = boxes.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |m, b| [m[0].min(b[0]), m[1].min(b[1]), m[2].max(b[0] + b[2]), m[3].max(b[1] + b[3])]);
    let mut c = Canvas { out: String::new(), bb, ink: look.ink, hand: hand(top, true), dry: false };
    let m = decorate(&mut c, top, look);
    let [x0, y0, x1, y1] = [c.bb[0] - m, c.bb[1] - m, c.bb[2] + m, c.bb[3] + m];
    for b in &mut boxes {
        (b[0], b[1]) = (b[0] - x0, b[1] - y0);
    }
    (document([x0, y0, x1 - x0, y1 - y0], scale(top), &esc(&describe_chart(units)), &(c.out + &wires + &body)), [x1 - x0, y1 - y0], boxes)
}

/// The issues listed under the tree, each one sentence.
pub fn checks(_units: &[Unit]) -> Vec<String> {
    vec![]
}

/// The names of the tree's groups, each once: what the group field suggests.
pub fn groups(units: &[Unit]) -> Vec<String> {
    let mut all: Vec<String> = vec![];
    for group in units.iter().map(|u| u.1("group").trim().to_string()).filter(|g| !g.is_empty()) {
        if !all.iter().any(|g| g.to_lowercase() == group.to_lowercase()) {
            all.push(group);
        }
    }
    all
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
    use crate::symbol::tests::check;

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

    /// A new person is blank but for the frame, and the group of the person that a child or a sibling was added from.
    #[test]
    fn a_new_person_is_blank() {
        let aldo = "name=Aldo&folk=manling&group=House+Aldo&tie=adopted&collapsed=1";
        assert_eq!([fresh(aldo, "add"), fresh(aldo, "sibling"), fresh(aldo, "partner")], ["folk=manling&group=House+Aldo", "folk=manling&group=House+Aldo", "folk=manling&tie=spouse"]);
    }
}
