//! Renders one unit mark to SVG. Pure string work with no web APIs, so `cargo test` checks it natively.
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
    let (w, h) = (x1 - x0 + 8.0, y1 - y0 + 8.0);
    let k = get("scale").trim().parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(100.0).clamp(10.0, 800.0) / 100.0;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{} {} {} {}\" width=\"{}\" height=\"{}\" stroke-linejoin=\"miter\" stroke-miterlimit=\"4\"><title>{}</title>{}</svg>",
        round(x0 - 4.0), round(y0 - 4.0), round(w), round(h), (w * k).round(), (h * k).round(), esc(&describe(get)), c.out
    )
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
