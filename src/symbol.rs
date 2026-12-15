//! Renders one unit mark to SVG, and a tree of marks to an order-of-battle chart. Pure string work
//! with no web APIs, so `cargo test` checks it natively.
//!
//! Layout follows military map symbols: a frame for the folk, an icon and two small marks inside,
//! size marks above, labels left and right. Everything is drawn on a 200 x 200 canvas around (100, 100).

use crate::art::{Art, FONT, FRAMES, ICONS, MOD1, MOD2};
use std::fmt::Write;

const INK: &str = "#1c1612";
const MAX_TEXT: usize = 48;
/// Drawn for a character the lettering has no glyph for.
const UNKNOWN: &str = "M1,1.5 L3,1.5 L3,4.5 L1,4.5 Z";
/// ponytail: accented Latin capitals are cut without their accents, and letters of other scripts
/// as the box above. Add glyphs to the font when a label needs them.
const PLAIN: &[(&str, char)] = &[("ÀÁÂÃÄÅĀ", 'A'), ("Ç", 'C'), ("ÈÉÊËĒ", 'E'), ("ÌÍÎÏĪ", 'I'), ("Ñ", 'N'), ("ÒÓÔÕÖØŌ", 'O'), ("ÙÚÛÜŪ", 'U'), ("ÝŸ", 'Y')];

/// (id, label, [light, medium, dark] fill)
pub const STANDINGS: &[(&str, &str, [&str; 3])] = &[
    ("kin", "Kin and oath-allies", ["#9cc3e6", "#4f8fcf", "#2d5f93"]),
    ("foe", "Grudge-foes", ["#f0998d", "#d9503f", "#9c2f22"]),
    ("neutral", "Neutral", ["#a9d6a0", "#57a85a", "#2f7038"]),
    ("unknown", "Unknown", ["#f0d98a", "#e0b83c", "#a8841f"]),
];

/// (id, label, mark, count). Marks: o = open pip, p = pip, b = bar, x = cross.
pub const SIZES: &[(&str, &str, char, usize)] = &[
    ("lone", "\u{25c7} Lone (hero, single beast)", 'o', 1),
    ("band", "\u{25c6} Band", 'p', 1),
    ("file", "\u{25c6}\u{25c6} File", 'p', 2),
    ("troop", "\u{25c6}\u{25c6}\u{25c6} Troop", 'p', 3),
    ("company", "I Company", 'b', 1),
    ("regiment", "II Regiment", 'b', 2),
    ("cohort", "III Cohort", 'b', 3),
    ("battle", "X Battle (wing of an army)", 'x', 1),
    ("army", "XX Army / Throng", 'x', 2),
    ("host", "XXX Great host", 'x', 3),
    ("alliance", "XXXX Grand alliance", 'x', 4),
];

pub const STATUSES: &[(&str, &str)] = &[
    ("present", "Present"),
    ("expected", "Expected / rumoured (dashed)"),
    ("bloodied", "Bloodied (one slash)"),
    ("destroyed", "Destroyed (crossed out)"),
];

/// (id, label, what is written beside the frame)
pub const ADJUST: &[(&str, &str, &str)] = &[
    ("reinforced", "Reinforced (+)", "(+)"),
    ("reduced", "Reduced (-)", "(-)"),
    ("both", "Reinforced and reduced (\u{b1})", "(\u{b1})"),
];

pub const FILLS: &[(&str, &str)] = &[
    ("light", "Light"),
    ("medium", "Medium"),
    ("dark", "Dark"),
    ("none", "No fill (coloured outline)"),
    ("custom", "Custom colour"),
];

/// Every pick-one option as (field name, [(id, label)]), so the page is built from the same tables.
pub fn choices() -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    let art = |t: &'static [Art]| t.iter().map(|a| (a.id, a.label)).collect::<Vec<_>>();
    vec![
        ("folk", FRAMES.iter().map(|f| (f.id, f.label)).collect()),
        ("icon", art(ICONS)),
        ("standing", STANDINGS.iter().map(|s| (s.0, s.1)).collect()),
        ("mod1", art(MOD1)),
        ("mod2", art(MOD2)),
        ("size", SIZES.iter().map(|s| (s.0, s.1)).collect()),
        ("status", STATUSES.to_vec()),
        ("adjust", ADJUST.iter().map(|a| (a.0, a.1)).collect()),
        ("fill", FILLS.to_vec()),
    ]
}

/// Escapes text for use inside HTML or SVG markup, and drops the characters XML cannot carry at all:
/// one stray control character would make the saved SVG unreadable.
pub fn esc(s: &str) -> String {
    let clean: String = s.chars().filter(|c| !c.is_control() && !matches!(c, '\u{fffe}' | '\u{ffff}')).collect();
    clean.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The mark in words, e.g. "Dwarf, Warriors (foot), II Regiment, Ironguard".
pub fn describe(get: &dyn Fn(&str) -> String) -> String {
    let all = choices();
    let picked = |key: &str| {
        let v = get(key);
        all.iter().find(|c| c.0 == key)?.1.iter().find(|o| o.0 == v).map(|o| o.1.to_string())
    };
    let written = |key: &str| Some(get(key).trim().chars().take(MAX_TEXT).collect::<String>()).filter(|t| !t.is_empty());
    // an inscription is drawn in place of the icon, so it takes the icon's place here too
    let parts = [picked("folk"), written("inscription").or_else(|| picked("icon")), picked("size"), written("name")];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    if parts.is_empty() { "Unit mark".into() } else { parts.join(", ") }
}

/// The characters a label is drawn with: capitals only, the curly quotes and long dashes that
/// phones type as their plain forms, and never more than `MAX_TEXT` of them.
fn letters(t: &str) -> Vec<char> {
    t.trim()
        .chars()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{2032}' | '`' | '\u{b4}' => '\'',
            '\u{201c}' | '\u{201d}' | '\u{201e}' | '\u{2033}' => '"',
            '\u{2010}'..='\u{2015}' | '\u{2212}' => '-',
            c => c,
        })
        .flat_map(char::to_uppercase)
        .map(|c| PLAIN.iter().find(|p| p.0.contains(c)).map_or(c, |p| p.1))
        .take(MAX_TEXT)
        .collect()
}

/// The letters of `t` in the set's stroke font, each with where it starts along the line, and the
/// length of the line, all in font grid units. Every letter takes its own width, so that an I
/// does not stand in a gap.
fn set(t: &str) -> (Vec<(&'static str, f64)>, f64) {
    let (mut run, mut x) = (vec![], 0.0);
    for ch in letters(t) {
        if ch.is_whitespace() {
            x += 2.5;
            continue;
        }
        let glyph = FONT.iter().find(|g| g.0 == ch).map_or(UNKNOWN, |g| g.1);
        let (lo, hi) = points(glyph).iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.0), r.1.max(p.0)));
        run.push((glyph, x - lo));
        x += hi - lo + 1.5;
    }
    (run, (x - 1.5).max(0.0))
}

/// A file-name-safe version of `describe`: letters and digits kept, everything else a single dash.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars().flat_map(char::to_lowercase) {
        if ch.is_alphanumeric() {
            out.push(ch);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

fn round(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn points(d: &str) -> Vec<(f64, f64)> {
    d.split(' ')
        .filter_map(|t| t.get(1..)?.split_once(','))
        .filter_map(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))
        .collect()
}

/// Top and bottom of the outline `pts` along the vertical line at `x` (its whole height if the line misses it).
fn span(pts: &[(f64, f64)], x: f64) -> (f64, f64) {
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for (i, a) in pts.iter().enumerate() {
        let b = pts[(i + 1) % pts.len()];
        if a.0 != b.0 && (a.0 - x) * (b.0 - x) <= 0.0 {
            let y = a.1 + (x - a.0) / (b.0 - a.0) * (b.1 - a.1);
            lo = lo.min(y);
            hi = hi.max(y);
        }
    }
    if lo > hi {
        pts.iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.1), r.1.max(p.1)))
    } else {
        (lo, hi)
    }
}

/// Where the mitred corners of the closed outline `pts` come to a point when it is stroked `width`
/// wide. A sharp corner, such as a goblin's ear, reaches well past the outline itself; one too
/// sharp for the mitre limit of 4 is cut off flat and has no tip.
fn tips(pts: &[(f64, f64)], width: f64) -> impl Iterator<Item = (f64, f64)> + '_ {
    let unit = |x: f64, y: f64| (x / x.hypot(y), y / x.hypot(y));
    (0..pts.len()).filter_map(move |i| {
        let (a, p, b) = (pts[(i + pts.len() - 1) % pts.len()], pts[i], pts[(i + 1) % pts.len()]);
        let (u, v) = (unit(p.0 - a.0, p.1 - a.1), unit(b.0 - p.0, b.1 - p.1));
        let reach = width / 2.0 * (2.0 / (1.0 + u.0 * v.0 + u.1 * v.1)).sqrt();
        let out = unit(u.0 - v.0, u.1 - v.1);
        (reach <= width * 2.0 && out.0.is_finite()).then_some((p.0 + out.0 * reach, p.1 + out.1 * reach))
    })
}

struct Canvas {
    out: String,
    /// Bounding box of everything drawn so far: left, top, right, bottom.
    bb: [f64; 4],
    ink: &'static str,
}

impl Canvas {
    /// Scales path `d` by `s`, moves it by (tx, ty) and grows the bounding box by `pad` around it.
    fn place(&mut self, d: &str, s: f64, tx: f64, ty: f64, pad: f64) -> String {
        let mut out = String::new();
        for tok in d.split(' ') {
            match tok.get(1..).and_then(|rest| rest.split_once(',')) {
                Some((x, y)) => {
                    let x = x.parse::<f64>().unwrap_or(0.0) * s + tx;
                    let y = y.parse::<f64>().unwrap_or(0.0) * s + ty;
                    self.bb = [self.bb[0].min(x - pad), self.bb[1].min(y - pad), self.bb[2].max(x + pad), self.bb[3].max(y + pad)];
                    let _ = write!(out, "{}{},{} ", &tok[..1], round(x), round(y));
                }
                None if tok == "Z" => out.push_str("Z "),
                None => {}
            }
        }
        out.truncate(out.trim_end().len());
        out
    }

    fn stroke(&mut self, d: &str, s: f64, tx: f64, ty: f64, width: f64, more: &str) {
        let d = self.place(d, s, tx, ty, width / 2.0);
        if !d.is_empty() {
            let _ = write!(self.out, "<path d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"{more}/>", self.ink, round(width));
        }
    }

    fn solid(&mut self, d: &str, tx: f64, ty: f64) {
        let d = self.place(d, 1.0, tx, ty, 0.0);
        if !d.is_empty() {
            let _ = write!(self.out, "<path d=\"{d}\" fill=\"{}\" fill-rule=\"evenodd\"/>", self.ink);
        }
    }

    fn art(&mut self, a: &Art, x: f64, y: f64, width: f64) {
        self.stroke(a.stroke, 1.0, x, y, width, "");
        self.solid(a.fill, x, y);
    }

    /// Lettering in the set's own stroke font, capitals `cap` tall with their middle at `y`.
    /// `anchor` -1 ends the text at `x`, 0 centres it on `x`, 1 starts it at `x`.
    fn text(&mut self, t: &str, x: f64, y: f64, cap: f64, anchor: f64) {
        let (run, length) = set(t);
        let u = cap / 6.0;
        let left = x - length * u * (1.0 - anchor) / 2.0;
        let mut d = String::new();
        for (glyph, at) in run {
            d += &self.place(glyph, u, left + at * u, y - cap / 2.0, 0.4 * u);
            d.push(' ');
        }
        if !d.is_empty() {
            // bevelled, so that the sharp corners of an N or a W are cut off flat and not drawn out into spikes
            let _ = write!(self.out, "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"bevel\"/>", d.trim_end(), self.ink, round(0.8 * u));
        }
    }
}

/// Draws the mark described by `get` (field name to value, empty when unset) as a standalone SVG document.
pub fn render(get: &dyn Fn(&str) -> String) -> String {
    let find = |table: &'static [Art], key: &str| {
        let v = get(key);
        table.iter().find(|a| a.id == v)
    };
    let on = |key: &str| get(key) == "1";

    let folk = get("folk");
    let frame = FRAMES.iter().find(|f| f.id == folk).unwrap_or(&FRAMES[0]);
    let standing = get("standing");
    let tones = STANDINGS.iter().find(|s| s.0 == standing).unwrap_or(&STANDINGS[0]).2;
    let custom = get("colour");
    let is_hex = custom.len() == 7 && custom.starts_with('#') && custom[1..].bytes().all(|b| b.is_ascii_hexdigit());
    let (fill, ink) = match get("fill").as_str() {
        "none" => ("none", tones[2]),
        "custom" if is_hex => (custom.as_str(), INK),
        "medium" => (tones[1], INK),
        "dark" => (tones[2], INK),
        _ => (tones[0], INK),
    };

    let pts = points(frame.d);
    let (mut fx0, mut fy0, mut fx1, mut fy1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for &(x, y) in &pts {
        (fx0, fy0, fx1, fy1) = (fx0.min(x), fy0.min(y), fx1.max(x), fy1.max(y));
    }
    let (cx, cy) = (100.0, 100.0 + frame.dy);
    let status = get("status");
    let mut c = Canvas { out: String::new(), bb: [fx0, fy0, fx1, fy1], ink };

    // The frame, with any stacked copies stepping away behind it.
    let stack = get("stack").parse::<usize>().unwrap_or(1).clamp(1, 4);
    let mut dash = String::new();
    if status == "expected" {
        // the dashes are stretched a little so that a whole number of them goes round the outline
        let around: f64 = (0..pts.len()).map(|i| (pts[i].0 - pts[(i + 1) % pts.len()].0).hypot(pts[i].1 - pts[(i + 1) % pts.len()].1)).sum();
        let k = around / (around / 19.0).round().max(1.0) / 19.0;
        dash = format!(" stroke-dasharray=\"{} {}\"", round(12.0 * k), round(7.0 * k));
    }
    for k in (0..stack).rev() {
        let d = c.place(frame.d, 1.0, k as f64 * 9.0, k as f64 * 9.0, 2.5);
        let _ = write!(c.out, "<path d=\"{d}\" fill=\"{fill}\" stroke=\"{ink}\" stroke-width=\"5\"{dash}/>");
    }
    let far = (stack - 1) as f64 * 9.0;
    for (x, y) in tips(&pts, 5.0) {
        c.bb = [c.bb[0].min(x), c.bb[1].min(y), c.bb[2].max(x + far), c.bb[3].max(y + far)];
    }

    // Inside the frame: an inscription takes the place of the icon.
    let inscription = get("inscription");
    let (run, length) = set(&inscription);
    if !run.is_empty() {
        // as tall as fits a line 66 wide, and no taller than 26
        c.text(&inscription, cx, cy, (6.0 * 66.0 / length).min(26.0), 0.0);
    } else if let Some(a) = find(ICONS, "icon") {
        c.art(a, cx, cy, 4.5);
    }
    if let Some(a) = find(MOD1, "mod1") {
        c.art(a, cx, cy - 34.0, 3.5);
    }
    if let Some(a) = find(MOD2, "mod2") {
        c.art(a, cx, cy + 34.0, 3.5);
    }

    // Above the frame, each thing stacking on the last: size marks, warband bracket, feint chevron, head count.
    let mut top = fy0;
    let mut half = 0.0;
    let size = get("size");
    if let Some(&(_, _, kind, n)) = SIZES.iter().find(|s| s.0 == size) {
        let (shape, step, w, h) = match kind {
            'b' => ("M0,12 L0,-12", 14.0, 5.0, 24.0),
            'x' => ("M-11,11 L11,-11 M11,11 L-11,-11", 28.0, 27.0, 22.0),
            _ => ("M0,-9 L9,0 L0,9 L-9,0 Z", 24.0, 18.0, 18.0),
        };
        let y = top - 9.0 - h / 2.0;
        for i in 0..n {
            let x = cx + (i as f64 - (n - 1) as f64 / 2.0) * step;
            match kind {
                'p' => c.solid(shape, x, y),
                'o' => c.stroke(shape, 1.0, x, y, 4.0, ""),
                _ => c.stroke(shape, 1.0, x, y, 5.0, ""),
            }
        }
        half = ((n - 1) as f64 * step + w) / 2.0;
        top = y - h / 2.0;
    }
    if on("warband") {
        let w = (half + 12.0).max(38.0);
        let y = top.min(fy0 - 22.0) - 10.0;
        let (left, right) = (span(&pts, cx - w).0, span(&pts, cx + w).0);
        c.stroke(&format!("M{},{left} L{},{y} L{},{y} L{},{right}", cx - w, cx - w, cx + w, cx + w), 1.0, 0.0, 0.0, 5.0, "");
        top = y - 2.5;
    }
    if on("feint") {
        let (w, y) = ((fx1 - fx0) * 0.45, top - 7.0);
        // an odd number of dashes, stretched to fit: the peak is solid and both ends finish on a whole dash
        let length = 2.0 * w.hypot(30.0);
        let n = (((length + 6.0) / 15.0 - 1.0) / 2.0).round().max(1.0) * 2.0 + 1.0;
        let k = length / (15.0 * n - 6.0);
        let dashes = format!(" stroke-dasharray=\"{} {}\"", round(9.0 * k), round(6.0 * k));
        c.stroke(&format!("M{},{y} L{cx},{} L{},{y}", cx - w, y - 30.0, cx + w), 1.0, 0.0, 0.0, 4.0, &dashes);
        top = y - 32.0;
    }
    let labels = on("labels");
    if labels {
        c.text(&get("count"), cx, top - 20.0, 20.0, 0.0);
    }

    // Below the frame: the commander's banner pole, and the direction of march from its foot. The foot
    // hangs lower than the arrow is long (50 + 16), so no bearing can swing the arrow back into a frame.
    let low = fy1 + (stack - 1) as f64 * 9.0 + 72.0;
    let mut root = (cx, span(&pts, cx).1);
    if on("command") {
        // the pole stands on the lowest corner of the frame, the leftmost if there are several
        root = pts.iter().fold((f64::MAX, f64::MIN), |b, p| if p.1 > b.1 || (p.1 == b.1 && p.0 < b.0) { *p } else { b });
        c.stroke(&format!("M{},{} L{},{low}", root.0, root.1, root.0), 1.0, 0.0, 0.0, 5.0, "");
    }
    if let Some(deg) = get("direction").trim().parse::<f64>().ok().filter(|d| d.is_finite()) {
        let (sin, cos) = deg.to_radians().sin_cos();
        let (x1, y1) = (root.0 + 50.0 * sin, low - 50.0 * cos);
        // a cut corner at the foot: a mitred one would spike out past the edge of the picture
        c.stroke(&format!("M{},{} L{},{low} L{x1},{y1}", root.0, root.1, root.0), 1.0, 0.0, 0.0, 5.0, " stroke-linejoin=\"bevel\"");
        let head = format!(
            "M{},{} L{},{} L{},{} Z",
            x1 + 16.0 * sin, y1 - 16.0 * cos, x1 + 9.0 * cos, y1 + 9.0 * sin, x1 - 9.0 * cos, y1 - 9.0 * sin
        );
        c.solid(&head, 0.0, 0.0);
    }

    if status == "bloodied" || status == "destroyed" {
        c.stroke(&format!("M{},{} L{},{}", fx0 - 8.0, fy1 + 8.0, fx1 + 8.0, fy0 - 8.0), 1.0, 0.0, 0.0, 5.0, "");
    }
    if status == "destroyed" {
        c.stroke(&format!("M{},{} L{},{}", fx0 - 8.0, fy0 - 8.0, fx1 + 8.0, fy1 + 8.0), 1.0, 0.0, 0.0, 5.0, "");
    }

    // Four rows either side, each field always in the same place. The reinforced mark is a choice
    // rather than a label, so it stays when the labels are switched off.
    let row = |i: usize| (fy0 + fy1) / 2.0 + (i as f64 - 1.5) * 28.0;
    let right = fx1 + (stack - 1) as f64 * 9.0 + 12.0;
    let adjust = get("adjust");
    c.text(ADJUST.iter().find(|a| a.0 == adjust).map_or("", |a| a.2), right, row(0), 20.0, 1.0);
    if labels {
        for (i, key) in ["sighted", "location", "wargear", "name"].iter().enumerate() {
            c.text(&get(key), fx0 - 12.0, row(i), 20.0, -1.0);
        }
        for (i, key) in ["commander", "notes", "throng"].iter().enumerate() {
            c.text(&get(key), right, row(i + 1), 20.0, 1.0);
        }
    }

    let [x0, y0, x1, y1] = c.bb;
    let (w, h, k) = (x1 - x0 + 8.0, y1 - y0 + 8.0, scale(get));
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{} {} {} {}\" width=\"{}\" height=\"{}\" stroke-linejoin=\"miter\" stroke-miterlimit=\"4\"><title>{}</title>{}</svg>",
        round(x0 - 4.0), round(y0 - 4.0), round(w), round(h), (w * k).round(), (h * k).round(), esc(&describe(get)), c.out
    )
}

/// The export size asked for, as a factor: 100 percent unless the field says otherwise.
fn scale(get: &dyn Fn(&str) -> String) -> f64 {
    get("scale").trim().parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(100.0).clamp(10.0, 800.0) / 100.0
}

// An order-of-battle chart is a list of units, each with its depth below the top unit and each ahead
// of the units under it: the order they are read in, and the order a link keeps them in.

/// A unit to draw: its depth, and its fields as `render` reads them.
pub type Unit<'a> = (usize, &'a dyn Fn(&str) -> String);

/// Clear ground kept between neighbouring marks of a chart, and between one row and the next.
const GAP: f64 = 40.0;
const DROP: f64 = 60.0;

/// The ink of the lines that join a chart, lighter than that of its marks. A commander's pole or the stem
/// of a direction arrow can lie right along the line down to the units under its unit, and an upright size
/// bar stands in line with the line from above: in the marks' own ink, the line would swallow them.
const LINE: &str = "#8a7f6d";

/// The most units a chart holds. A link is not to be trusted: a hundred thousand empty units in one
/// kept a browser busy for over a minute. Long before this many, a chart is too wide to read.
const MAX_UNITS: usize = 500;

/// The unit that unit `i` is under: the nearest one ahead of it that stands higher.
fn over<T>(units: &[(usize, T)], i: usize) -> Option<usize> {
    (0..i).rev().find(|&p| units[p].0 < units[i].0)
}

/// Where each mark of a chart stands: takes every unit's depth and the viewBox of its mark, and returns
/// how far to move each mark from where it was drawn. Each depth is a row, hung DROP below the lowest
/// mark of the row above. The units under one unit stand side by side, each with all that is under it
/// in a column of its own, and the unit stands midway over the first and the last of them. Columns
/// never share ground, so no two marks can meet.
/// ponytail: a column for every unit makes a chart of many small units very wide. Hang the lowest
/// level in a stack under its unit, as staff charts do, when that starts to matter.
fn layout(units: &[(usize, [f64; 4])]) -> Vec<(f64, f64)> {
    let n = units.len();
    // how far each unit, with all that is under it, reaches left and right of the middle of its frame
    let mut reach: Vec<(f64, f64)> = units.iter().map(|u| (100.0 - u.1[0], u.1[0] + u.1[2] - 100.0)).collect();
    // where each unit stands, measured from the first unit of its group, and from the first unit under it
    let (mut x, mut mid) = (vec![0.0; n], vec![0.0; n]);
    // from the last unit back, so that all under a unit is settled before the unit itself
    for i in (0..n).rev() {
        let mut before: Option<usize> = None;
        for j in (i + 1..n).take_while(|&j| units[j].0 > units[i].0).filter(|&j| units[j].0 == units[i].0 + 1) {
            if let Some(b) = before {
                x[j] = x[b] + reach[b].1 + GAP + reach[j].0;
            }
            before = Some(j);
        }
        if let Some(last) = before {
            mid[i] = x[last] / 2.0;
            reach[i] = (reach[i].0.max(mid[i] + reach[i + 1].0), reach[i].1.max(mid[i] + reach[last].1));
        }
    }
    let mut y = vec![0.0; units.iter().map(|u| u.0 + 1).max().unwrap_or(0)];
    for d in 1..y.len() {
        let row = |d: usize| units.iter().filter(move |u| u.0 == d).map(|u| u.1);
        y[d] = y[d - 1] + row(d - 1).map(|b| b[1] + b[3]).fold(f64::MIN, f64::max) + DROP - row(d).map(|b| b[1]).fold(f64::MAX, f64::min);
    }
    for i in 0..n {
        if let Some(p) = over(units, i) {
            x[i] += x[p] - mid[p];
        }
    }
    (0..n).map(|i| (x[i], y[units[i].0])).collect()
}

/// A chart in words, e.g. "Dwarf, Lord / General, XX Army / Throng: order of battle of 15".
pub fn describe_chart(units: &[Unit]) -> String {
    format!("{}: order of battle of {}", describe(units[0].1), units.len())
}

/// Draws an order-of-battle chart of `units`, each given as its depth and its fields: every mark just
/// as `render` draws it, in a row with the others of its depth, and joined by a line to the unit it is
/// under. Returns the SVG document, its width and height, and the box of each mark within it as left,
/// top, width and height, for the page to lay a target over each. The top unit's export size sets
/// the picture's.
pub fn chart(units: &[Unit]) -> (String, [f64; 2], Vec<[f64; 4]>) {
    let marks: Vec<String> = units.iter().map(|u| render(u.1)).collect();
    // each mark's real size is the viewBox of its own drawing
    let shape = |mark: &String| {
        let mut b = [0.0; 4];
        for (v, n) in b.iter_mut().zip(mark.split("viewBox=\"").nth(1).unwrap_or("").split(['"', ' '])) {
            *v = n.parse().unwrap_or(0.0);
        }
        b
    };
    let shapes: Vec<(usize, [f64; 4])> = units.iter().zip(&marks).map(|(u, m)| (u.0, shape(m))).collect();
    let spots = layout(&shapes);
    // how high row `d` reaches: the lines to it turn halfway up the clear ground above it
    let head = |d: usize| shapes.iter().zip(&spots).filter(|(s, _)| s.0 == d).map(|(s, at)| at.1 + s.1[1]).fold(f64::MAX, f64::min);

    let (mut lines, mut body, mut boxes) = (String::new(), String::new(), vec![]);
    for (i, mark) in marks.iter().enumerate() {
        let ((x, y), b) = (spots[i], shapes[i].1);
        boxes.push([x + b[0], y + b[1], b[2], b[3]]);
        let drawing = &mark[mark.find('>').map_or(0, |at| at + 1)..mark.len() - "</svg>".len()];
        let _ = write!(body, "<g transform=\"translate({},{})\">{drawing}</g>", round(x), round(y));
        if let Some(p) = over(units, i) {
            // From a little above this mark up, across, and up to the foot of the frame above. The line stops
            // as far short of the mark's paint as size marks stand off their frame (9, and the viewBox keeps 4
            // of it): a line that touched an upright size bar would swallow it. The marks are drawn over the
            // lines, so a line is hidden where it runs behind anything of the mark above, and a pole or an
            // arrow stem that lies along it shows in its own darker ink.
            let folk = units[p].1("folk");
            let frame = FRAMES.iter().find(|f| f.id == folk).unwrap_or(&FRAMES[0]);
            let (turn, foot) = (round(head(units[i].0) - DROP / 2.0), round(spots[p].1 + span(&points(frame.d), 100.0).1));
            let _ = write!(lines, "M{0},{1} L{0},{turn} L{2},{turn} L{2},{foot} ", round(x + 100.0), round(y + b[1] - 5.0), round(spots[p].0 + 100.0));
        }
    }
    if !lines.is_empty() {
        lines = format!("<path d=\"{}\" fill=\"none\" stroke=\"{LINE}\" stroke-width=\"4\"/>", lines.trim_end());
    }

    let (x0, y0) = boxes.iter().fold((f64::MAX, f64::MAX), |m, b| (m.0.min(b[0]), m.1.min(b[1])));
    let (x1, y1) = boxes.iter().fold((f64::MIN, f64::MIN), |m, b| (m.0.max(b[0] + b[2]), m.1.max(b[1] + b[3])));
    let (w, h, k) = (x1 - x0, y1 - y0, scale(units[0].1));
    for b in &mut boxes {
        (b[0], b[1]) = (b[0] - x0, b[1] - y0);
    }
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{} {} {} {}\" width=\"{}\" height=\"{}\" stroke-linejoin=\"miter\" stroke-miterlimit=\"4\"><title>{}</title>{lines}{body}</svg>",
        round(x0), round(y0), round(w), round(h), (w * k).round(), (h * k).round(), esc(&describe_chart(units))
    );
    (svg, [w, h], boxes)
}

/// One step of building a chart: "add" puts a copy of unit `at` last under it, "sibling" puts one
/// beside it, after it and all that is under it, "cut" removes it with all that is under it, "left"
/// and "right" swap it, and all under it, with its neighbour under the same unit. Returns the unit to
/// edit next. The top unit stays and stands alone, a full chart takes no more, and anything else that
/// cannot be done is left undone.
pub fn edit<T: Clone>(units: &mut Vec<(usize, T)>, at: usize, what: &str) -> usize {
    let depth = units[at].0;
    // all under a unit follows it, up to the next unit that is no deeper
    let end = |units: &[(usize, T)], from: usize| (from + 1..units.len()).find(|&j| units[j].0 <= units[from].0).unwrap_or(units.len());
    let stop = end(units, at);
    match what {
        "add" if units.len() < MAX_UNITS => {
            units.insert(stop, (depth + 1, units[at].1.clone()));
            stop
        }
        "sibling" if at > 0 && units.len() < MAX_UNITS => {
            units.insert(stop, (depth, units[at].1.clone()));
            stop
        }
        "cut" if at > 0 => {
            units.drain(at..stop);
            (0..at).rev().find(|&p| units[p].0 < depth).unwrap_or(0)
        }
        "left" => match (0..at).rev().find(|&p| units[p].0 <= depth) {
            Some(p) if units[p].0 == depth => {
                units[p..stop].rotate_left(at - p);
                p
            }
            _ => at,
        },
        "right" if stop < units.len() && units[stop].0 == depth => {
            let far = end(units, stop);
            units[at..far].rotate_left(stop - at);
            at + far - stop
        }
        _ => at,
    }
}

/// A chart as a link keeps it: the top unit's fields just as a link to a single mark has them, then
/// every other unit as `&sub=`, its depth, and its own fields.
/// ponytail: every unit spells out all its fields, some 250 characters each. Give the units under
/// the first a shorter form when links grow too long to pass around.
pub fn to_link(units: &[(usize, String)]) -> String {
    units.iter().enumerate().map(|(i, u)| if i == 0 { u.1.clone() } else { format!("&sub={}&{}", u.0, u.1) }).collect()
}

/// Reads a link back into a chart, so a link to a single mark is a chart of one. Whatever depths it
/// claims, no unit is let stand as high as the first, or more than one step below the unit before it,
/// and however long it is, no more units are read than a chart holds.
pub fn from_link(link: &str) -> Vec<(usize, String)> {
    let mut units: Vec<(usize, String)> = vec![];
    for part in link.split("&sub=").take(MAX_UNITS) {
        let (depth, fields) = match units.last() {
            None => (0, part),
            Some(before) => {
                let (depth, fields) = part.split_once('&').unwrap_or((part, ""));
                (depth.parse().unwrap_or(1).clamp(1, before.0 + 1), fields)
            }
        };
        units.push((depth, fields.to_string()));
    }
    units
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn mark(pairs: &[(&str, &str)]) -> String {
        let m: HashMap<&str, &str> = pairs.iter().copied().collect();
        render(&|k| m.get(k).copied().unwrap_or("").to_string())
    }

    /// The drawing part must be a single well-formed element with finite numbers and a real size.
    fn check(svg: &str) -> Vec<f64> {
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"), "{svg}");
        let drawing = svg.split("</title>").nth(1).expect("title");
        assert!(!drawing.contains("NaN") && !drawing.contains("inf"), "{svg}");
        assert_eq!(drawing.matches('<').count(), drawing.matches("<path d=\"").count() + 1, "{svg}");
        let vb: Vec<f64> = svg.split("viewBox=\"").nth(1).unwrap().split('"').next().unwrap().split(' ').map(|v| v.parse().unwrap()).collect();
        assert!(vb.len() == 4 && vb[2] > 100.0 && vb[3] > 80.0, "{svg}");
        vb
    }

    type Path<'a> = (&'a str, Vec<(Vec<(f64, f64)>, bool)>);

    /// Every path of a drawing: the attributes after `d`, and its subpaths as (points, closed).
    fn paths(svg: &str) -> Vec<Path<'_>> {
        fn path(part: &str) -> Path<'_> {
            let (d, rest) = part.split_once('"').unwrap();
            let mut subs: Vec<(Vec<(f64, f64)>, bool)> = vec![];
            for tok in d.split(' ') {
                if tok == "Z" {
                    subs.last_mut().unwrap().1 = true;
                } else {
                    let (x, y) = tok[1..].split_once(',').unwrap();
                    if tok.starts_with('M') {
                        subs.push((vec![], false));
                    }
                    subs.last_mut().unwrap().0.push((x.parse().unwrap(), y.parse().unwrap()));
                }
            }
            (rest.split("/>").next().unwrap(), subs)
        }
        svg.split("<path d=\"").skip(1).map(path).collect()
    }

    /// How far the paint of a drawing reaches, as left, top, right, bottom: its points and half the
    /// stroke width around them, plus the tips of the mitred corners of its first `tipped` paths.
    fn painted(svg: &str, tipped: usize) -> [f64; 4] {
        let mut e = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        let mut grow = |x: f64, y: f64, r: f64| e = [e[0].min(x - r), e[1].min(y - r), e[2].max(x + r), e[3].max(y + r)];
        let unit = |v: (f64, f64)| (v.0 / v.0.hypot(v.1), v.1 / v.0.hypot(v.1));
        for (nth, (attrs, subs)) in paths(svg).into_iter().enumerate() {
            let hw = attrs.split("stroke-width=\"").nth(1).map_or(0.0, |w| w.split('"').next().unwrap().parse::<f64>().unwrap() / 2.0);
            for (pts, closed) in subs {
                let n = pts.len();
                for i in 0..n {
                    grow(pts[i].0, pts[i].1, hw);
                    if nth >= tipped || hw == 0.0 || attrs.contains("bevel") || (!closed && (i == 0 || i == n - 1)) {
                        continue;
                    }
                    let (a, p, b) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
                    let (d1, d2) = (unit((p.0 - a.0, p.1 - a.1)), unit((b.0 - p.0, b.1 - p.1)));
                    // the tip of a mitred corner lies this many half-widths out along the outer bisector
                    let ratio = 1.0 / ((1.0 + d1.0 * d2.0 + d1.1 * d2.1) / 2.0).sqrt();
                    let out = (d1.0 - d2.0, d1.1 - d2.1);
                    if out.0.hypot(out.1) > 1e-9 && ratio <= 4.0 {
                        grow(p.0 + unit(out).0 * hw * ratio, p.1 + unit(out).1 * hw * ratio, 0.0);
                    }
                }
            }
        }
        e
    }

    fn inside(outline: &[(f64, f64)], p: (f64, f64)) -> bool {
        let mut hit = false;
        for (i, a) in outline.iter().enumerate() {
            let b = outline[(i + 1) % outline.len()];
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                hit = !hit;
            }
        }
        hit
    }

    /// The picture is cut to fit what is painted, and nothing drawn around a frame lands inside one,
    /// on every frame, stacked or not, with and without the banner pole.
    #[test]
    fn layout_holds() {
        let labels = [("labels", "1"), ("name", "Ironguard"), ("throng", "3rd Throng"), ("count", "1,250"), ("sighted", "Dawn"), ("location", "East gate"), ("wargear", "Great axes"), ("commander", "Thane Borri"), ("notes", "Oath-sworn")];
        let mut extras = vec![labels.to_vec(), vec![("feint", "1")], vec![("adjust", "both")], vec![("warband", "1"), ("size", "army")]];
        extras.extend(["lone", "troop", "cohort", "alliance"].map(|s| vec![("size", s)]));
        extras.extend(["0", "30", "90", "180", "225", "330"].map(|d| vec![("direction", d)]));
        for frame in FRAMES {
            for (stack, command) in [("1", ""), ("1", "1"), ("2", ""), ("4", ""), ("4", "1")] {
                let base = [("folk", frame.id), ("stack", stack), ("command", command), ("icon", "foot"), ("status", "expected")];
                let plain = mark(&base);
                let plain = paths(&plain);
                let frames: Vec<&Vec<(f64, f64)>> = plain.iter().take(stack.parse().unwrap()).map(|p| &p.1[0].0).collect();
                for extra in &extras {
                    let svg = mark(&[&base[..], extra].concat());
                    // the frames are drawn first, and theirs are the corners the picture is cut to fit
                    let (vb, tight, reach) = (check(&svg), painted(&svg, frames.len()), painted(&svg, usize::MAX));
                    let what = format!("{} stack {stack} command {command:?} with {extra:?}", frame.id);
                    // exactly 4 clear of the strokes and of the frame's corners on every side, and no other mitred corner pokes out of the picture
                    for (i, sign) in [(0, -1.0), (1, -1.0), (2, 1.0), (3, 1.0)] {
                        let edge = if i < 2 { vb[i] } else { vb[i - 2] + vb[i] };
                        assert!((edge - tight[i] - sign * 4.0).abs() < 0.02, "{what}: edge {i} is at {edge}, strokes reach {}", tight[i]);
                        assert!((reach[i] - edge) * sign < 0.02, "{what}: edge {i} is at {edge}, a corner reaches {}", reach[i]);
                    }
                    if extra[0].0 == "warband" {
                        continue; // its legs stand on the outline by design
                    }
                    for (attrs, subs) in paths(&svg).into_iter().filter(|p| !plain.contains(p)) {
                        for (pts, closed) in subs {
                            // a stroke may start on the outline, as the stem of the arrow does, so its first point is let off
                            let pts = &pts[usize::from(attrs.contains("stroke=") && !closed)..];
                            for (i, a) in pts.iter().enumerate() {
                                let b = pts[(i + 1).min(pts.len() - 1)];
                                for t in 0..8 {
                                    let p = (a.0 + (b.0 - a.0) * t as f64 / 8.0, a.1 + (b.1 - a.1) * t as f64 / 8.0);
                                    assert!(!frames.iter().any(|f| inside(f, p)), "{what}: {p:?} is inside a frame");
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_choice_renders() {
        let paths = FRAMES.iter().map(|f| f.d).chain([ICONS, MOD1, MOD2].into_iter().flatten().flat_map(|a| [a.stroke, a.fill])).chain(FONT.iter().map(|g| g.1));
        for d in paths.filter(|d| !d.is_empty()) {
            for tok in d.split(' ') {
                let ok = tok == "Z" || (tok.starts_with(['M', 'L']) && tok[1..].split_once(',').is_some_and(|(x, y)| x.parse::<f64>().is_ok() && y.parse::<f64>().is_ok()));
                assert!(ok, "bad path token {tok:?} in {d:?}");
            }
        }
        let busy = [("labels", "1"), ("name", "Ironguard"), ("throng", "3rd Throng"), ("count", "1,250"), ("command", "1"), ("warband", "1"), ("feint", "1"), ("direction", "135"), ("stack", "3")];
        for (name, items) in choices() {
            for (id, _) in items {
                let mut pairs = busy.to_vec();
                pairs.push((name, id));
                check(&mark(&pairs));
            }
        }
        // a label to the left pushes the drawing's left edge out, and the scale sets the pixel size
        let plain = check(&mark(&[]));
        let named = check(&mark(&[("labels", "1"), ("name", "Ironguard")]));
        assert!(named[0] < plain[0] - 100.0 && named[1] == plain[1]);
        assert!(mark(&[("scale", "200")]).contains(&format!("width=\"{}\"", (plain[2] * 2.0).round())));
        assert_eq!(slug(&describe(&|k| if k == "name" { " Karak & Sons! ".into() } else { String::new() })), "karak-sons");
        // letters that grow when capitalised still fit the frame, and a phone's curly apostrophe is a plain one
        assert_eq!(check(&mark(&[("inscription", "\u{df}\u{df}\u{df}\u{df}\u{df}\u{df}\u{df}\u{df}")])), plain);
        let drawn = |name| mark(&[("labels", "1"), ("name", name)]).split("</title>").nth(1).unwrap().to_string();
        assert_eq!(drawn("Thorek\u{2019}s \u{2013} Own"), drawn("Thorek's - Own"));
        assert_eq!(drawn("Khaz\u{e2}d-d\u{fb}m"), drawn("KHAZAD-DUM"));
        // the marks the renderer writes itself, and the plain forms it turns typed characters into, all have glyphs
        for ch in ADJUST.iter().flat_map(|a| a.2.chars()).chain("\"'-".chars()) {
            assert!(FONT.iter().any(|g| g.0 == ch), "the font has no {ch}");
        }
        // narrow letters take less room than wide ones, and a space takes some
        let length = |t| set(t).1;
        assert!(length("III") < length("MMM") && length("M M") > length("MM"));
        // an inscription names the mark in place of the icon it covers
        assert!(mark(&[("folk", "dwarf"), ("icon", "foot"), ("inscription", "Iron")]).contains("<title>Dwarf, Iron</title>"));
    }

    #[test]
    fn hostile_input_stays_inert() {
        let svg = mark(&[
            ("labels", "1"),
            ("name", "<script>alert(1)</script>\"'\u{1}\u{c}\u{fffe}"),
            ("inscription", "\u{1F525}\u{e9}<\u{df}"),
            ("fill", "custom"),
            ("colour", "\"><script>"),
            ("folk", "nobody"),
            ("icon", "\"/><script>"),
            ("direction", "1e999"),
            ("scale", "NaN"),
            ("stack", "99"),
            ("count", &"9".repeat(500)),
        ]);
        let vb = check(&svg);
        assert!(!svg.contains("<script") && svg.contains("&lt;script&gt;"), "{svg}");
        assert!(!svg.chars().any(|c| c.is_control() || c == '\u{fffe}'), "XML cannot carry these: {svg:?}");
        assert!(vb[2] < 2000.0, "text is capped: {vb:?}");
    }

    /// A chart of 15 units over 3 levels, in looks that stretch their marks every way. No mark comes
    /// nearer another than the chart's own spacing, every unit hangs below the one it is under, which
    /// stands midway over its own, and the lines between them turn in clear ground.
    #[test]
    fn chart_keeps_its_marks_apart() {
        // which unit each is under, and its look
        let tree: [(Option<usize>, &str); 15] = [
            (None, "folk=dwarf&icon=lord&size=army&command=1&labels=1&name=Throng of the Eastern Gate&commander=Thane Borri&count=1,250&scale=50"),
            (Some(0), "icon=foot&size=regiment&stack=3&labels=1&name=Ironguard&throng=3rd Throng"),
            (Some(1), "icon=foot&size=company"),
            (Some(1), "icon=foot&size=company&status=destroyed"),
            (Some(1), "icon=spears&size=company&adjust=reinforced&fill=none"),
            (Some(0), "folk=manling&icon=cavalry&size=regiment&direction=90&labels=1&name=Outriders of the Border Princes"),
            (Some(5), "folk=manling&icon=cavalry&size=troop&direction=200&command=1"),
            (Some(0), "icon=crossbows&size=cohort&warband=1&feint=1&labels=1&count=600&sighted=Dawn&location=East gate&wargear=Great axes&notes=Oath-sworn"),
            (Some(7), "folk=elf&icon=bows&size=company&standing=neutral&fill=none"),
            (Some(7), "folk=elf&icon=bows&size=file&standing=neutral&labels=1&name=Wardens"),
            (Some(7), "folk=other&icon=beasts&size=band&stack=4&command=1"),
            (Some(7), "folk=goblin&icon=foot&standing=foe&status=expected"),
            (Some(0), "folk=orc&icon=brutes&standing=foe&labels=1&sighted=Three nights past, by the ford&throng=Sworn to no host that we know of"),
            (Some(0), "inscription=IRON&size=company"),
            (Some(13), "icon=monster&size=lone&labels=1&name=The Anvil"),
        ];
        let maps: Vec<HashMap<&str, &str>> = tree.iter().map(|u| u.1.split('&').filter_map(|p| p.split_once('=')).collect()).collect();
        let gets: Vec<_> = maps.iter().map(|m| move |k: &str| m.get(k).copied().unwrap_or("").to_string()).collect();
        let mut units: Vec<Unit> = vec![];
        for (i, (up, _)) in tree.iter().enumerate() {
            units.push((up.map_or(0, |p| units[p].0 + 1), &gets[i]));
        }
        let n = units.len();
        let (svg, size, boxes) = chart(&units);

        // the picture: as large as its marks need and as the top unit's export size asks, every mark in it as drawn alone
        let vb: Vec<f64> = svg.split("viewBox=\"").nth(1).unwrap().split('"').next().unwrap().split(' ').map(|v| v.parse().unwrap()).collect();
        let head = &svg[..svg.find("<path").unwrap()];
        assert!(svg.starts_with("<svg ") && svg.ends_with("</g></svg>"), "{head}");
        assert_eq!((vb[2], vb[3], boxes.len()), (round(size[0]), round(size[1]), n));
        assert!(head.contains(&format!(" width=\"{}\" height=\"{}\" ", (size[0] / 2.0).round(), (size[1] / 2.0).round())), "{head}");
        assert!(head.ends_with("<title>Dwarf, Lord / General, XX Army / Throng, Throng of the Eastern Gate: order of battle of 15</title>"), "{head}");
        let spots: Vec<(f64, f64)> = svg.split("<g transform=\"translate(").skip(1).map(|g| g.split(')').next().unwrap().split_once(',').unwrap()).map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap())).collect();
        assert_eq!(spots.len(), n);
        for (i, unit) in units.iter().enumerate() {
            let alone = render(unit.1);
            let (own, at, b) = (check(&alone), spots[i], boxes[i]);
            assert!(svg.contains(&format!("\">{}</g>", &alone[alone.find('>').unwrap() + 1..alone.len() - 6])), "unit {i} is not drawn as it is alone");
            let moved = [at.0 + own[0] - vb[0], at.1 + own[1] - vb[1], own[2], own[3]];
            assert!((0..4).all(|k| (b[k] - moved[k]).abs() < 0.02), "unit {i} has the box {b:?}, its mark lies at {moved:?}");
            assert!(b[0] > -0.01 && b[1] > -0.01 && b[0] + b[2] < size[0] + 0.01 && b[1] + b[3] < size[1] + 0.01, "unit {i} is cut off: {b:?} in {size:?}");
            for (j, a) in boxes[..i].iter().enumerate() {
                let apart = a[0] + a[2] + GAP < b[0] + 0.01 || b[0] + b[2] + GAP < a[0] + 0.01 || a[1] + a[3] + DROP < b[1] + 0.01 || b[1] + b[3] + DROP < a[1] + 0.01;
                assert!(apart, "units {j} and {i} are too close: {a:?} and {b:?}");
            }
        }

        // the first path holds the lines, one for each unit that is under another
        let all = paths(&svg);
        assert!(all.iter().all(|p| p.1.iter().all(|s| s.0.iter().all(|q| q.0.is_finite() && q.1.is_finite()))), "a number that is none");
        let lines = &all[0].1;
        assert_eq!(lines.len(), n - 1);
        // in an ink of their own, which no mark has: the stem of unit 5's arrow lies right along the line down to unit 6, and must show
        assert_eq!((svg.matches(LINE).count(), svg.find(LINE) < svg.find("<g ")), (1, true));
        for (i, (up, _)) in tree.iter().enumerate() {
            let under: Vec<usize> = (0..n).filter(|&j| tree[j].0 == Some(i)).collect();
            if let (Some(&first), Some(&last)) = (under.first(), under.last()) {
                assert!((spots[first].0 + spots[last].0 - 2.0 * spots[i].0).abs() < 0.03, "unit {i} does not stand midway over its own");
                assert!(under.windows(2).all(|w| spots[w[0]].0 < spots[w[1]].0), "the units under {i} are out of order");
            }
            let Some(p) = *up else { continue };
            let (top, foot) = (boxes[i][1] + vb[1], boxes[p][1] + boxes[p][3] + vb[1]);
            assert!(top > foot + DROP - 0.01, "unit {i} does not hang below unit {p}");
            // its line: up from just short of its own top, across in the clear ground between the rows, and up to the foot of the frame above
            let line = &lines[i - 1].0;
            let (turn, from, to) = (line[1].1, spots[i].0 + 100.0, spots[p].0 + 100.0);
            let runs = [(from, top - 5.0), (from, turn), (to, turn), (to, line[3].1)];
            assert!(line.len() == 4 && (0..4).all(|k| (line[k].0 - runs[k].0).abs() < 0.02 && (line[k].1 - runs[k].1).abs() < 0.02), "the line of unit {i} runs {line:?}, not {runs:?}");
            assert!(turn < top - 20.0 && turn > foot + 20.0, "the line of unit {i} turns at {turn}, between {foot} and {top}");
            assert!(boxes.iter().all(|b| turn < b[1] + vb[1] || turn > b[1] + b[3] + vb[1]), "the line of unit {i} crosses a mark");
            let frame = FRAMES.iter().find(|f| f.id == maps[p].get("folk").copied().unwrap_or("dwarf")).unwrap();
            let end = line[3].1 - spots[p].1;
            assert!(inside(&points(frame.d), (100.0, end - 1.0)) && !inside(&points(frame.d), (100.0, end + 1.0)), "the line of unit {i} does not end at the foot of the frame above");
        }
    }

    /// A chart is built a step at a time, and a link keeps it whole.
    #[test]
    fn chart_is_built_and_kept() {
        let said = |units: &[(usize, char)]| units.iter().map(|u| format!("{}{}", u.0, u.1)).collect::<String>();
        let mut units = vec![(0, 'a')];
        // a new unit goes last under the one it is added to, as a copy of it, and is the one to edit next
        for (to, name) in [(0, 'b'), (0, 'c'), (1, 'd')] {
            let new = edit(&mut units, to, "add");
            assert_eq!(units[new], (units[to].0 + 1, units[to].1));
            units[new].1 = name;
        }
        assert_eq!(said(&units), "0a1b2d1c");
        // a sibling goes beside its unit, after all that is under it, as a copy of the unit alone; the top unit has none
        let mut more = units.clone();
        assert_eq!((edit(&mut more, 1, "sibling"), said(&more).as_str()), (3, "0a1b2d1b1c"));
        assert_eq!((edit(&mut more, 2, "sibling"), edit(&mut more, 0, "sibling"), said(&more).as_str()), (3, 0, "0a1b2d2d1b1c"));
        // a unit moves with all that is under it, and only among the units under the same one
        assert_eq!((edit(&mut units, 1, "right"), said(&units).as_str()), (2, "0a1c1b2d"));
        assert_eq!((edit(&mut units, 2, "right"), said(&units).as_str()), (2, "0a1c1b2d"));
        assert_eq!((edit(&mut units, 3, "left"), edit(&mut units, 3, "right"), said(&units).as_str()), (3, 3, "0a1c1b2d"));
        assert_eq!((edit(&mut units, 2, "left"), said(&units).as_str()), (1, "0a1b2d1c"));
        assert_eq!((edit(&mut units, 1, "left"), edit(&mut units, 0, "left"), edit(&mut units, 0, "right"), said(&units).as_str()), (1, 0, 0, "0a1b2d1c"));
        // a unit is cut with all that is under it, leaving the unit above to edit; the top unit stays
        assert_eq!((edit(&mut units, 1, "cut"), said(&units).as_str()), (0, "0a1c"));
        assert_eq!((edit(&mut units, 0, "cut"), edit(&mut units, 1, "polish"), said(&units).as_str()), (0, 1, "0a1c"));

        let kept = vec![(0, "folk=elf&name=A%26B".to_string()), (1, "folk=orc".to_string()), (2, String::new()), (1, "folk=orc&labels=1".to_string())];
        assert_eq!(to_link(&kept), "folk=elf&name=A%26B&sub=1&folk=orc&sub=2&&sub=1&folk=orc&labels=1");
        assert_eq!(from_link(&to_link(&kept)), kept);
        // a link to a single mark, as the page has always written them, is a chart of one and stays as it was
        let single = "folk=elf&icon=foot&name=&labels=1&scale=100";
        assert_eq!((from_link(single), to_link(&from_link(single)).as_str()), (vec![(0, single.to_string())], single));
        assert_eq!(from_link(""), [(0, String::new())]);
        // depths that make no tree are pulled into one
        let depths: Vec<usize> = from_link("a=1&sub=7&b=2&sub=0&c=3&sub=x&sub=3&d=4").iter().map(|u| u.0).collect();
        assert_eq!(depths, [0, 1, 1, 1, 2]);
        // a link cannot fill a chart past what it holds, and nor can the button
        let mut full = from_link(&"&sub=1".repeat(MAX_UNITS * 3));
        assert_eq!((full.len(), edit(&mut full, 7, "add"), edit(&mut full, 7, "sibling"), full.len()), (MAX_UNITS, 7, 7, MAX_UNITS));
        assert_eq!((edit(&mut full, 7, "cut"), edit(&mut full, 3, "add"), full.len()), (0, 4, MAX_UNITS));
        assert_eq!((edit(&mut full, 7, "cut"), edit(&mut full, 3, "sibling"), full.len()), (0, 5, MAX_UNITS));
    }

    /// `cargo test gallery -- --ignored` writes target/gallery.html: every folk against a spread
    /// of options, to look over after changing the artwork or the layout.
    #[test]
    #[ignore]
    fn gallery() {
        let looks = [
            "icon=foot&mod1=shields&mod2=veteran&size=regiment&labels=1&name=Ironguard&throng=3rd Throng",
            "icon=cavalry&size=company&command=1&direction=90&labels=1&name=Outriders&adjust=reinforced",
            "icon=bows&size=cohort&warband=1&feint=1&labels=1&count=600&standing=neutral",
            "icon=brutes&status=destroyed&stack=3&adjust=both&labels=1&name=Stone trolls&standing=foe",
            "icon=beasts&status=expected&size=band&standing=foe&fill=dark&direction=0",
            "icon=monster&size=lone&fill=none&standing=unknown&status=bloodied&command=1",
            "inscription=IRON&fill=custom&colour=#c9a227&mod1=runic&mod2=heavy&size=alliance&warband=1",
            "icon=lord&command=1&warband=1&feint=1&size=army&direction=200&stack=2&adjust=reduced&labels=1&count=1,250&sighted=Dawn&location=East gate&wargear=Great axes&name=Ironguard&commander=Thane Borri&notes=Oath-sworn&throng=3rd Throng",
        ];
        let mut html = String::from("<body style='margin:8px;background:#efe6d0;display:flex;flex-wrap:wrap;gap:10px;align-items:center'>");
        for look in looks {
            for frame in FRAMES {
                let m: HashMap<&str, &str> = look.split('&').filter_map(|p| p.split_once('=')).chain([("folk", frame.id), ("scale", "70")]).collect();
                html += &render(&|k| m.get(k).copied().unwrap_or("").to_string());
            }
            html += "<hr style='flex-basis:100%;margin:0;border:0;border-top:1px solid #cdbfa5'>";
        }
        std::fs::write("target/gallery.html", html).unwrap();
    }
}
