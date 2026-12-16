//! Renders one unit mark to SVG, and a tree of marks to an order-of-battle chart. Pure string work
//! with no web APIs, so `cargo test` checks it natively.
//!
//! Layout follows military map symbols: a frame for the folk, an icon and two small marks inside,
//! size marks above, labels left and right. Everything is drawn on a 200 x 200 canvas around (100, 100).

use crate::art::{Art, Frame, FONT, FRAMES, ICONS, ICON_GROUPS, MOD1, MOD2, RUNES};
use crate::imperial::{self, Style};
use crate::typefaces::{BLOCKLETTER, VELTHOVEN};
use std::fmt::Write;

/// A round mark 16 across, cut as a dozen straight strokes: the dot of a NATO squad.
const DOT: &str = "M8,0 L6.93,4 L4,6.93 L0,8 L-4,6.93 L-6.93,4 L-8,0 L-6.93,-4 L-4,-6.93 L0,-8 L4,-6.93 L6.93,-4 Z";
/// The same struck through, the team or crew of NATO marks.
const RING: &str = "M8,0 L6.93,4 L4,6.93 L0,8 L-4,6.93 L-6.93,4 L-8,0 L-6.93,-4 L-4,-6.93 L0,-8 L4,-6.93 L6.93,-4 Z M-11,11 L11,-11";
/// A blob of sealing wax.
const WAX: &str = "M0,-22 L6.03,-18.55 L12.93,-17.8 L15.78,-11.46 L20.92,-6.8 L19.5,0 L20.92,6.8 L15.78,11.46 L12.93,17.8 L6.03,18.55 L0,22 L-6.03,18.55 L-12.93,17.8 L-15.78,11.46 L-20.92,6.8 L-19.5,0 L-20.92,-6.8 L-15.78,-11.46 L-12.93,-17.8 L-6.03,-18.55 Z";
const MAX_TEXT: usize = 48;
/// Drawn for a character the lettering has no glyph for.
const UNKNOWN: &str = "M1,1.5 L3,1.5 L3,4.5 L1,4.5 Z";
/// ponytail: accented Latin letters are written without their accents, and letters of other scripts
/// as the box above. Add glyphs to the fonts when a label needs them.
#[rustfmt::skip]
const PLAIN: &[(&str, char)] = &[
    ("ÀÁÂÃÄÅĀ", 'A'), ("Ç", 'C'), ("ÈÉÊËĒ", 'E'), ("ÌÍÎÏĪ", 'I'), ("Ñ", 'N'), ("ÒÓÔÕÖØŌ", 'O'), ("ÙÚÛÜŪ", 'U'), ("ÝŸ", 'Y'),
    ("àáâãäåā", 'a'), ("ç", 'c'), ("èéêëē", 'e'), ("ìíîïī", 'i'), ("ñ", 'n'), ("òóôõöøō", 'o'), ("ùúûüū", 'u'), ("ýÿ", 'y'),
];

/// (id, label). Each look has its own colours for them, in this order.
pub const STANDINGS: &[(&str, &str)] = &[("kin", "Kin and oath-allies"), ("foe", "Grudge-foes"), ("neutral", "Neutral"), ("unknown", "Unknown")];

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

/// (id, label) of the letterings every label and title of a chart is written in: the even pen strokes
/// of a staff chart, or runes cut in stone. Each mode has its own, which a chart can change.
pub const LETTERINGS: &[(&str, &str)] = &[("military", "Military: even pen strokes"), ("runes", "Dwarf runes: cut in stone")];
/// The 40k mode's, with its own first: the title, marking and motto of a chart in blackletter, as they
/// are written, and the labels of its units in block capitals.
const GRIM_LETTERINGS: &[(&str, &str)] = &[("imperial", "Imperial: blackletter titles, block-capital labels"), LETTERINGS[0], LETTERINGS[1]];

/// The looks of the fantasy mode, each unit in its folk's frame. The first is the look a new chart
/// starts in, and the colours the marks were drawn in before there were looks.
#[rustfmt::skip]
pub const LOOKS: &[Style] = &[
    Style { id: "plain", label: "Plain: the marks' own colours on white", framing: "folk", paper: "#ffffff", ink: "#1c1612", line: "#8a7f6d",
        tones: [["#9cc3e6", "#4f8fcf", "#2d5f93"], ["#f0998d", "#d9503f", "#9c2f22"], ["#a9d6a0", "#57a85a", "#2f7038"], ["#f0d98a", "#e0b83c", "#a8841f"]],
        outline: false, lines: "solid", border: "none", crest: "none", seal: "none" },
    Style { id: "ledger", label: "Grudge ledger: red ink on yellowed vellum", framing: "folk", paper: "#efe3c2", ink: "#2e1a10", line: "#9b2a1d",
        tones: [["#c8d0cf", "#8fa3a6", "#5b7276"], ["#e8b09e", "#c0583f", "#86291b"], ["#d2d4ae", "#a3a76b", "#6a6e3c"], ["#ecd49a", "#cfa64d", "#8f6c22"]],
        outline: false, lines: "double", border: "double", crest: "book", seal: "wax" },
    Style { id: "illuminated", label: "Illuminated: lapis and gold leaf on cream", framing: "folk", paper: "#f7efdc", ink: "#2b1d0e", line: "#b8902f",
        tones: [["#b9c9ea", "#4f6fb8", "#2a3f7e"], ["#eab0a6", "#b8392c", "#7d1c14"], ["#c6dcb8", "#6c9a52", "#3d6330"], ["#f0dc9a", "#d6aa3a", "#94701a"]],
        outline: false, lines: "double", border: "gothic", crest: "crown", seal: "wax" },
    Style { id: "ranger", label: "Ranger's map: coloured pencil on oilcloth", framing: "folk", paper: "#e6e8d5", ink: "#283022", line: "#6b7752",
        tones: [["#c3d3ec", "#5b80c4", "#28509a"], ["#efbcb2", "#d65a48", "#b02a1a"], ["#c4e0bd", "#55a05a", "#2c7434"], ["#f0e1a6", "#d5ad3a", "#957414"]],
        outline: true, lines: "dashed", border: "rule", crest: "none", seal: "none" },
    Style { id: "runestone", label: "Rune-stone: pale runes cut in slate", framing: "folk", paper: "#2a2c2e", ink: "#e6e1d3", line: "#8f8a7c",
        tones: [["#34414d", "#45596b", "#5a7896"], ["#4d2a26", "#6e3530", "#94463c"], ["#34412f", "#46593e", "#5d7a50"], ["#4d4429", "#6b5d34", "#8f7c42"]],
        outline: false, lines: "solid", border: "gothic", crest: "axes", seal: "none" },
    Style { id: "forge", label: "Forge: ember and gold on blackened iron", framing: "folk", paper: "#17120f", ink: "#f2d9a0", line: "#c0662a",
        tones: [["#232d38", "#33465a", "#4d6f94"], ["#3d1a12", "#62271a", "#b0482e"], ["#1f2a1b", "#2f4228", "#4e7040"], ["#3a2f12", "#5a481a", "#8f7426"]],
        outline: false, lines: "chain", border: "double", crest: "anvil", seal: "none" },
    Style { id: "mono", label: "Black and white, for printing", framing: "folk", paper: "#ffffff", ink: "#000000", line: "#7a7a7a",
        tones: [["#ffffff", "#d0d0d0", "#909090"]; 4], outline: false, lines: "solid", border: "rule", crest: "none", seal: "none" },
];

/// (id, label, the icon drawn as the crest)
pub const CRESTS: &[(&str, &str, &str)] = &[("none", "None", ""), ("crown", "Crown", "lord"), ("axes", "Crossed axes", "foot"), ("anvil", "Anvil", "smith"), ("book", "Open book", "priest"), ("hold", "Hold", "garrison")];

/// The tables one mode draws from.
pub struct Kit {
    frames: &'static [Frame],
    icons: &'static [Art],
    /// The headings the page sorts the icons under: see `art::ICON_GROUPS`.
    icon_groups: &'static [(&'static str, &'static str)],
    mod1: &'static [Art],
    mod2: &'static [Art],
    standings: &'static [(&'static str, &'static str)],
    sizes: &'static [(&'static str, &'static str, char, usize)],
    statuses: &'static [(&'static str, &'static str)],
    looks: &'static [Style],
    crests: &'static [(&'static str, &'static str, &'static str)],
    letterings: &'static [(&'static str, &'static str)],
    lettering: &'static str,
}

const FANTASY: Kit = Kit { frames: FRAMES, icons: ICONS, icon_groups: ICON_GROUPS, mod1: MOD1, mod2: MOD2, standings: STANDINGS, sizes: SIZES, statuses: STATUSES, looks: LOOKS, crests: CRESTS, letterings: LETTERINGS, lettering: "runes" };
const GRIM: Kit = Kit {
    frames: imperial::SERVICES,
    icons: imperial::ICONS,
    icon_groups: &[],
    mod1: imperial::MOD1,
    mod2: imperial::MOD2,
    standings: imperial::STANDINGS,
    sizes: imperial::SIZES,
    statuses: imperial::STATUSES,
    looks: imperial::STYLES,
    crests: imperial::CRESTS,
    letterings: GRIM_LETTERINGS,
    lettering: "imperial",
};

/// The tables of a mode: "40k" is the Imperial Guard, anything else the fantasy folk.
fn kit(mode: &str) -> &'static Kit {
    if mode == "40k" {
        &GRIM
    } else {
        &FANTASY
    }
}

/// The look a unit is drawn in: one of its mode's, and the first if it names none of them.
fn style(get: &dyn Fn(&str) -> String) -> &'static Style {
    let looks = kit(&get("mode")).looks;
    looks.iter().find(|s| s.id == get("style")).unwrap_or(&looks[0])
}

/// The paper of the look a unit is drawn in, for the page to lay under the pictures.
pub fn paper(get: &dyn Fn(&str) -> String) -> &'static str {
    style(get).paper
}

/// A chart-wide choice: what `key` asks for if `table` has it, else the look's own.
fn knob(get: &dyn Fn(&str) -> String, key: &str, own: &'static str, table: &[(&'static str, &'static str)]) -> &'static str {
    let v = get(key);
    table.iter().find(|t| t.0 == v).map_or(own, |t| t.0)
}

/// A typeface's letters as `typefaces` outlines them: (letter, the width of its room, outline).
type Face = &'static [(char, f64, &'static str)];

/// How a lettering draws its letters: with an even pen, cut as wedges in stone, or as the filled
/// outlines of a typeface, in capitals (true) or as they are written.
#[derive(Clone, Copy)]
enum Hand {
    Pen,
    Runes,
    Type(Face, bool),
}

/// The hand of a unit's labels or, with `title`, of its chart's title, marking and motto: as the chart
/// asks, or as its mode writes.
fn hand(get: &dyn Fn(&str) -> String, title: bool) -> Hand {
    let kit = kit(&get("mode"));
    match knob(get, "lettering", kit.lettering, kit.letterings) {
        "military" => Hand::Pen,
        "runes" => Hand::Runes,
        _ if title => Hand::Type(VELTHOVEN, false),
        _ => Hand::Type(BLOCKLETTER, true),
    }
}

/// The frame a unit is drawn in, and the place of its standing in the table. A NATO look shapes the
/// frame by standing, a plain one draws every unit in the friendly box, and the others by folk or service.
fn frame_of(get: &dyn Fn(&str) -> String) -> (&'static Frame, usize) {
    let kit = kit(&get("mode"));
    let standing = get("standing");
    let rank = kit.standings.iter().position(|s| s.0 == standing).unwrap_or(0);
    let folk = get("folk");
    let frame = match knob(get, "frames", style(get).framing, imperial::FRAMINGS) {
        "app6" => &imperial::APP6[rank],
        "plain" => &imperial::APP6[0],
        _ => kit.frames.iter().find(|f| f.id == folk).unwrap_or(&kit.frames[0]),
    };
    (frame, rank)
}

/// Every pick-one option of a mode as (field name, [(id, label)]), so the page is built from the same tables.
pub fn choices(mode: &str) -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    let kit = kit(mode);
    let art = |t: &'static [Art]| t.iter().map(|a| (a.id, a.label)).collect::<Vec<_>>();
    let mut all = vec![
        ("folk", kit.frames.iter().map(|f| (f.id, f.label)).collect()),
        ("icon", art(kit.icons)),
        ("standing", kit.standings.to_vec()),
        ("mod1", art(kit.mod1)),
        ("mod2", art(kit.mod2)),
        ("size", kit.sizes.iter().map(|s| (s.0, s.1)).collect()),
        ("status", kit.statuses.to_vec()),
        ("adjust", ADJUST.iter().map(|a| (a.0, a.1)).collect()),
        ("fill", FILLS.to_vec()),
        ("style", kit.looks.iter().map(|s| (s.id, s.label)).collect()),
        ("lines", imperial::LINES.to_vec()),
        ("border", imperial::BORDERS.to_vec()),
        ("crest", kit.crests.iter().map(|c| (c.0, c.1)).collect()),
        ("seal", imperial::SEALS.to_vec()),
        ("lettering", kit.letterings.to_vec()),
    ];
    // the fantasy folk keep their own frames in every look
    if mode == "40k" {
        all.push(("frames", imperial::FRAMINGS.to_vec()));
    }
    all
}

/// The headings a picker of a mode sorts its choices under, each as (the first choice under it, heading):
/// only the fantasy folk's unit types have them.
pub fn groups(mode: &str, name: &str) -> &'static [(&'static str, &'static str)] {
    if name == "icon" {
        kit(mode).icon_groups
    } else {
        &[]
    }
}

/// Escapes text for use inside HTML or SVG markup, and drops the characters XML cannot carry at all:
/// one stray control character would make the saved SVG unreadable.
pub fn esc(s: &str) -> String {
    let clean: String = s.chars().filter(|c| !c.is_control() && !matches!(c, '\u{fffe}' | '\u{ffff}')).collect();
    clean.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The mark in words, e.g. "Dwarf, Warriors (foot), II Regiment, Ironguard".
pub fn describe(get: &dyn Fn(&str) -> String) -> String {
    let all = choices(&get("mode"));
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

/// The characters a label is drawn with: in capitals if `caps`, the curly quotes and long dashes that
/// phones type as their plain forms, and never more than `MAX_TEXT` of them.
fn letters(t: &str, caps: bool) -> Vec<char> {
    let t = if caps { t.trim().to_uppercase() } else { t.trim().to_string() };
    t.chars()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{2032}' | '`' | '\u{b4}' => '\'',
            '\u{201c}' | '\u{201d}' | '\u{201e}' | '\u{2033}' => '"',
            '\u{2010}'..='\u{2015}' | '\u{2212}' => '-',
            c => c,
        })
        .map(|c| PLAIN.iter().find(|p| p.0.contains(c)).map_or(c, |p| p.1))
        .take(MAX_TEXT)
        .collect()
}

/// The letters of `t` in `hand`, each with where it starts along the line, and the length of the line,
/// all in font grid units. A typeface gives each letter the room it was cut for. The pen and the chisel
/// give every letter its own width, so that an I does not stand in a gap, and the runes stand further
/// apart: their wedges are twice the pen's width.
fn set(t: &str, hand: Hand) -> (Vec<(&'static str, f64)>, f64) {
    let (mut run, mut x) = (vec![], 0.0);
    if let Hand::Type(face, caps) = hand {
        for ch in letters(t, caps) {
            let ch = if ch.is_whitespace() { ' ' } else { ch };
            // a letter the typeface has not is the box, in a room as wide as the pen's
            let (room, glyph) = face.iter().find(|g| g.0 == ch).map_or((4.0, UNKNOWN), |g| (g.1, g.2));
            if !glyph.is_empty() {
                run.push((glyph, x));
            }
            x += room;
        }
        return (run, x);
    }
    let (font, gap) = if let Hand::Runes = hand { (RUNES, 2.1) } else { (FONT, 1.5) };
    for ch in letters(t, true) {
        if ch.is_whitespace() {
            x += 2.5;
            continue;
        }
        let glyph = font.iter().find(|g| g.0 == ch).map_or(UNKNOWN, |g| g.1);
        let (lo, hi) = points(glyph).iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.0), r.1.max(p.0)));
        run.push((glyph, x - lo));
        x += hi - lo + gap;
    }
    (run, (x - gap).max(0.0))
}

/// The strokes of glyph `d` as a chisel cuts them in stone: each straight stroke a wedge, 1.6 across
/// at its widest, that narrows to a point over its last 1.8 at either end and runs on 0.3 past where
/// the stroke ends, as cuts that meet do. Every wedge is wound the same way round, so where two cross,
/// both stay filled.
fn cut(d: &str) -> String {
    let (half, taper, over) = (0.8, 1.8_f64, 0.3);
    let mut out = String::new();
    for line in d.split('M').filter(|l| !l.trim().is_empty()) {
        let mut pts = points(&format!("M{line}"));
        if line.trim_end().ends_with('Z') {
            pts.push(pts[0]);
        }
        for w in pts.windows(2) {
            let ((ax, ay), (bx, by)) = (w[0], w[1]);
            let long = (bx - ax).hypot(by - ay);
            if long == 0.0 {
                continue;
            }
            let (dx, dy) = ((bx - ax) / long, (by - ay) / long);
            let (ax, ay, bx, by) = (ax - dx * over, ay - dy * over, bx + dx * over, by + dy * over);
            let (t, nx, ny) = (taper.min(long / 2.0 + over), -dy * half, dx * half);
            let _ = write!(
                out,
                "M{ax},{ay} L{},{} L{},{} L{bx},{by} L{},{} L{},{} Z ",
                ax + dx * t + nx, ay + dy * t + ny, bx - dx * t + nx, by - dy * t + ny,
                bx - dx * t - nx, by - dy * t - ny, ax + dx * t - nx, ay + dy * t - ny
            );
        }
    }
    out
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

/// Path `d` stretched `sx` times across and `sy` times down.
fn stretch(d: &str, sx: f64, sy: f64) -> String {
    let at = |t: &str| t.split_once(',').map(|(x, y)| (x.parse().unwrap_or(0.0) * sx, y.parse().unwrap_or(0.0) * sy));
    let moved = d.split(' ').map(|t| match t.get(1..).and_then(at) {
        Some((x, y)) => format!("{}{},{}", &t[..1], round(x), round(y)),
        None => t.to_string(),
    });
    moved.collect::<Vec<_>>().join(" ")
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
    /// How its lettering is drawn.
    hand: Hand,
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

    fn solid(&mut self, d: &str, s: f64, tx: f64, ty: f64) {
        let d = self.place(d, s, tx, ty, 0.0);
        if !d.is_empty() {
            let _ = write!(self.out, "<path d=\"{d}\" fill=\"{}\" fill-rule=\"evenodd\"/>", self.ink);
        }
    }

    /// Art `a` at `s` times its size around (x, y), its strokes `width` wide, its span on a field
    /// reaching `field` (half-width, half-height) round the same middle.
    fn art(&mut self, a: &Art, s: f64, x: f64, y: f64, width: f64, field: (f64, f64)) {
        self.stroke(a.stroke, s, x, y, width, "");
        self.solid(a.fill, s, x, y);
        if !a.span.is_empty() {
            self.stroke(&stretch(a.span, field.0 / 100.0, field.1 / 100.0), 1.0, x, y, width, "");
        }
    }

    /// Lettering in the canvas's hand, capitals `cap` tall with their middle at `y`.
    /// `anchor` -1 ends the text at `x`, 0 centres it on `x`, 1 starts it at `x`.
    fn text(&mut self, t: &str, x: f64, y: f64, cap: f64, anchor: f64) {
        let (run, length) = set(t, self.hand);
        let u = cap / 6.0;
        let left = x - length * u * (1.0 - anchor) / 2.0;
        let mut d = String::new();
        for (glyph, at) in run {
            // a wedge or a typeface's letter is all paint, out to its own corners; a pen's stroke reaches half its width past its line
            let (glyph, pad) = match self.hand {
                Hand::Pen => (glyph.to_string(), 0.4 * u),
                Hand::Runes => (cut(glyph), 0.0),
                Hand::Type(..) => (glyph.to_string(), 0.0),
            };
            d += &self.place(&glyph, u, left + at * u, y - cap / 2.0, pad);
            d.push(' ');
        }
        let d = d.trim_end();
        if d.is_empty() {
            return;
        }
        if let Hand::Pen = self.hand {
            // bevelled, so that the sharp corners of an N or a W are cut off flat and not drawn out into spikes
            let _ = write!(self.out, "<path d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"bevel\"/>", self.ink, round(0.8 * u));
        } else {
            let _ = write!(self.out, "<path d=\"{d}\" fill=\"{}\"/>", self.ink);
        }
    }
}

/// Draws the mark described by `get` (field name to value, empty when unset) as a standalone SVG document.
pub fn render(get: &dyn Fn(&str) -> String) -> String {
    let kit = kit(&get("mode"));
    let find = |table: &'static [Art], key: &str| {
        let v = get(key);
        table.iter().find(|a| a.id == v)
    };
    let on = |key: &str| get(key) == "1";

    let (frame, rank) = frame_of(get);
    let look = style(get);
    let tones = look.tones[rank];
    // a look in one colour has nothing to tell the standings apart by, so an unfilled mark keeps its ink
    let (base, mono) = (look.ink, look.tones.iter().all(|t| *t == look.tones[0]));
    let custom = get("colour");
    let is_hex = custom.len() == 7 && custom.starts_with('#') && custom[1..].bytes().all(|b| b.is_ascii_hexdigit());
    let (fill, ink) = match get("fill").as_str() {
        _ if look.outline => ("none", tones[2]),
        "none" => ("none", if mono { base } else { tones[2] }),
        "custom" if is_hex => (custom.as_str(), base),
        "medium" => (tones[1], base),
        "dark" => (tones[2], base),
        _ => (tones[0], base),
    };

    let pts = points(frame.d);
    let (mut fx0, mut fy0, mut fx1, mut fy1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for &(x, y) in &pts {
        (fx0, fy0, fx1, fy1) = (fx0.min(x), fy0.min(y), fx1.max(x), fy1.max(y));
    }
    let (cx, cy) = (100.0, 100.0 + frame.dy);
    let status = get("status");
    let mut c = Canvas { out: String::new(), bb: [fx0, fy0, fx1, fy1], ink, hand: hand(get, false) };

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
        let at = k as f64 * 9.0;
        // a frame cut with gaps, as the spirits' is, has no closed outline to fill, so it is filled across them
        if !frame.d.contains('Z') {
            let whole = c.place(&format!("{} Z", frame.d.replace(" M", " L")), 1.0, at, at, 0.0);
            let _ = write!(c.out, "<path d=\"{whole}\" fill=\"{fill}\"/>");
        }
        let d = c.place(frame.d, 1.0, at, at, 2.5);
        let _ = write!(c.out, "<path d=\"{d}\" fill=\"{fill}\" stroke=\"{ink}\" stroke-width=\"5\"{dash}/>");
    }
    let far = (stack - 1) as f64 * 9.0;
    for (x, y) in tips(&pts, 5.0) {
        c.bb = [c.bb[0].min(x), c.bb[1].min(y), c.bb[2].max(x + far), c.bb[3].max(y + far)];
    }

    // Inside the frame: an inscription takes the place of the icon.
    let inscription = get("inscription");
    let (run, length) = set(&inscription, c.hand);
    if !run.is_empty() {
        // as tall as fits a line 66 wide, and no taller than 26
        c.text(&inscription, cx, cy, (6.0 * 66.0 / length).min(26.0), 0.0);
    } else if let Some(a) = find(kit.icons, "icon") {
        c.art(a, 1.0, cx, cy, 4.5, (frame.bx, frame.by));
    }
    if let Some(a) = find(kit.mod1, "mod1") {
        c.art(a, 1.0, cx, cy - 34.0, 3.5, (0.0, 0.0));
    }
    if let Some(a) = find(kit.mod2, "mod2") {
        c.art(a, 1.0, cx, cy + 34.0, 3.5, (0.0, 0.0));
    }

    // Above the frame, each thing stacking on the last: size marks, warband bracket, feint chevron, head count.
    let mut top = fy0;
    let mut half = 0.0;
    let size = get("size");
    if let Some(&(_, _, kind, n)) = kit.sizes.iter().find(|s| s.0 == size) {
        let (shape, step, w, h) = match kind {
            'b' => ("M0,12 L0,-12", 14.0, 5.0, 24.0),
            'x' => ("M-11,11 L11,-11 M11,11 L-11,-11", 28.0, 27.0, 22.0),
            'd' => (DOT, 22.0, 16.0, 16.0),
            // a ring struck through, the team or crew of NATO marks
            'c' => (RING, 0.0, 26.0, 26.0),
            _ => ("M0,-9 L9,0 L0,9 L-9,0 Z", 24.0, 18.0, 18.0),
        };
        let y = top - 9.0 - h / 2.0;
        for i in 0..n {
            let x = cx + (i as f64 - (n - 1) as f64 / 2.0) * step;
            match kind {
                'p' | 'd' => c.solid(shape, 1.0, x, y),
                'o' => c.stroke(shape, 1.0, x, y, 4.0, ""),
                'c' => c.stroke(shape, 1.0, x, y, 3.5, ""),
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
        c.solid(&head, 1.0, 0.0, 0.0);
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

/// The most units a chart holds. A link is not to be trusted: a hundred thousand empty units in one
/// kept a browser busy for over a minute. Long before this many, a chart is too wide to read.
pub const MAX_UNITS: usize = 500;

/// The unit that unit `i` is under: the nearest one ahead of it that stands higher.
pub fn over<T>(units: &[(usize, T)], i: usize) -> Option<usize> {
    (0..i).rev().find(|&p| units[p].0 < units[i].0)
}

/// Where each mark of a chart stands: takes every unit's depth and the viewBox of its mark, and returns
/// how far to move each mark from where it was drawn and, for a mark hung in a stack, where the stack's
/// line runs down. Each depth is a row, hung DROP below the lowest mark of the row above. The units
/// under one unit stand side by side, each with all that is under it in a column of its own, and the
/// unit stands midway over the first and the last of them. The lowest level is stacked instead, as on
/// staff charts: units under any unit but the top, with none under them, stand in one column under
/// their unit, each DROP below the last, and the line to them runs down the column's left, GAP / 2
/// clear of the widest. Columns never share ground, so no two marks can meet.
fn layout(units: &[(usize, [f64; 4])]) -> Vec<(f64, f64, Option<f64>)> {
    let n = units.len();
    // how far each unit, with all that is under it, reaches left and right of the middle of its frame
    let mut reach: Vec<(f64, f64)> = units.iter().map(|u| (100.0 - u.1[0], u.1[0] + u.1[2] - 100.0)).collect();
    // where each unit stands, measured from the first unit of its group, and from the first unit under it;
    // how far below its row it hangs in a stack, and how far left of its frame the stack's line runs
    let (mut x, mut mid, mut dy, mut spine) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![None; n]);
    // from the last unit back, so that all under a unit is settled before the unit itself
    for i in (0..n).rev() {
        let end = (i + 1..n).find(|&j| units[j].0 <= units[i].0).unwrap_or(n);
        let under: Vec<usize> = (i + 1..end).filter(|&j| units[j].0 == units[i].0 + 1).collect();
        let Some(&last) = under.last() else { continue };
        if units[i].0 > 0 && under.len() > 1 && under.len() == end - i - 1 {
            let s = under.iter().map(|&j| reach[j].0).fold(0.0, f64::max) + GAP / 2.0;
            for w in under.windows(2) {
                let (a, b) = (units[w[0]].1, units[w[1]].1);
                (dy[w[1]], spine[w[1]]) = (dy[w[0]] + a[1] + a[3] + DROP - b[1], Some(s));
            }
            reach[i] = (reach[i].0.max(s), under.iter().map(|&j| reach[j].1).fold(reach[i].1, f64::max));
        } else {
            for w in under.windows(2) {
                x[w[1]] = x[w[0]] + reach[w[0]].1 + GAP + reach[w[1]].0;
            }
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
    (0..n).map(|i| (x[i], y[units[i].0] + dy[i], spine[i].map(|s| x[i] + 100.0 - s))).collect()
}

/// A chart in words, e.g. "Dwarf, Lord / General, XX Army / Throng: order of battle of 15", or with the
/// chart's own title in place of the top unit.
pub fn describe_chart(units: &[Unit]) -> String {
    let title: String = units[0].1("title").trim().chars().take(MAX_TEXT).collect();
    let name = if title.is_empty() { describe(units[0].1) } else { title };
    format!("{name}: order of battle of {}", units.len())
}

/// The box a picture of `render` or `chart` is drawn in: its left, top, width and height.
fn viewbox(svg: &str) -> [f64; 4] {
    let mut b = [0.0; 4];
    for (v, n) in b.iter_mut().zip(svg.split("viewBox=\"").nth(1).unwrap_or("").split(['"', ' '])) {
        *v = n.parse().unwrap_or(0.0);
    }
    b
}

/// A picture of `render` or `chart` as it is saved: laid on the paper of its look. The page shows the
/// paper behind the picture instead, where the chart's targets lie between the two.
pub fn dress(svg: &str, get: &dyn Fn(&str) -> String) -> String {
    let Some(at) = svg.find("</title>") else { return svg.to_string() };
    // The paper reaches 10 past each edge. The picture's size in pixels is rounded, so its drawing falls a
    // sliver short of one pair of edges, up to half a pixel: 5 across at the smallest export size.
    let [x, y, w, h] = viewbox(svg);
    let (x0, y0, x1, y1, at) = (round(x - 10.0), round(y - 10.0), round(x + w + 10.0), round(y + h + 10.0), at + "</title>".len());
    format!("{}<path d=\"M{x0},{y0} L{x1},{y0} L{x1},{y1} L{x0},{y1} Z\" fill=\"{}\"/>{}", &svg[..at], paper(get), &svg[at..])
}

/// Joining lines `d` in `colour`, drawn after `pattern`. A double rule is the line drawn wide and cut
/// down its middle in the colour of the `paper`; barbed wire is the line with a cross every 18 along it.
/// The patterns are counted from where each line starts, so lines that lie on one another stay in step.
fn wire(d: &str, colour: &str, pattern: &str, paper: &str) -> String {
    let path = |d: &str, width: f64, colour: &str, more: &str| format!("<path d=\"{d}\" fill=\"none\" stroke=\"{colour}\" stroke-width=\"{width}\"{more}/>");
    match pattern {
        "dashed" => path(d, 4.0, colour, " stroke-dasharray=\"14 8\""),
        "dotted" => path(d, 5.0, colour, " stroke-dasharray=\"0.01 10\" stroke-linecap=\"round\""),
        "chain" => path(d, 4.0, colour, " stroke-dasharray=\"16 5 3 5\""),
        "double" => path(d, 11.0, colour, "") + &path(d, 4.0, paper, ""),
        // wide enough to hide a dotted line, the widest of the patterns for attached units
        "strip" => path(d, 6.0, colour, ""),
        "barbed" => {
            let mut barbs = String::new();
            for line in d.split('M').filter(|l| !l.trim().is_empty()) {
                let (pts, mut gone) = (points(&format!("M{line}")), 0.0_f64);
                for w in pts.windows(2) {
                    let ((ax, ay), (bx, by)) = (w[0], w[1]);
                    let long = (bx - ax).hypot(by - ay);
                    let mut t = (9.0 - gone).rem_euclid(18.0);
                    while t < long {
                        let (x, y) = (ax + (bx - ax) * t / long, ay + (by - ay) * t / long);
                        let (l, r, u, o) = (round(x - 4.5), round(x + 4.5), round(y - 4.5), round(y + 4.5));
                        let _ = write!(barbs, "M{l},{u} L{r},{o} M{r},{u} L{l},{o} ");
                        t += 18.0;
                    }
                    gone += long;
                }
            }
            path(d, 4.0, colour, "") + &path(barbs.trim_end(), 2.5, colour, "")
        }
        _ => path(d, 4.0, colour, ""),
    }
}

/// The trappings of a look around the chart already drawn into `c`: a title, a crest and the marking
/// above it, a motto and the marking again below it, a border round all of that, and a seal on the
/// border's foot. Each is set clear of all that is drawn before it. Returns the paper to leave round
/// it all: a little outside a border, a margin where there is none.
fn decorate(c: &mut Canvas, get: &dyn Fn(&str) -> String, s: &Style) -> f64 {
    let mid = (c.bb[0] + c.bb[2]) / 2.0;
    let (mut top, mut low, ink, hand) = (c.bb[1], c.bb[3], c.ink, c.hand);
    let written = |key: &str| Some(get(key)).filter(|t| !set(t, hand).0.is_empty());
    if let Some(title) = written("title") {
        c.text(&title, mid, top - 45.0, 30.0, 0.0);
        top -= 60.0;
    }
    let (kit, crest) = (kit(&get("mode")), get("crest"));
    let crest = kit.crests.iter().find(|t| t.0 == crest).or_else(|| kit.crests.iter().find(|t| t.0 == s.crest));
    if let Some(art) = crest.and_then(|t| kit.icons.iter().find(|a| a.id == t.2)) {
        c.art(art, 1.8, mid, top - 20.0 - 24.0 * 1.8, 6.0, (0.0, 0.0));
        top -= 20.0 + 48.0 * 1.8;
    }
    // a classification marking stands at the head and the foot of the sheet, as on a staff document
    let marking = written("marking");
    if let Some(marking) = &marking {
        c.ink = s.line;
        c.text(marking, mid, top - 30.0, 20.0, 0.0);
        c.ink = ink;
    }
    if let Some(footer) = written("footer") {
        c.text(&footer, mid, low + 39.0, 18.0, 0.0);
        low += 48.0;
    }
    if let Some(marking) = &marking {
        c.ink = s.line;
        c.text(marking, mid, low + 30.0, 20.0, 0.0);
        c.ink = ink;
    }

    let [l, t, r, b] = c.bb;
    let around = |m: f64| format!("M{},{} L{},{} L{},{} L{},{} Z", l - m, t - m, r + m, t - m, r + m, b + m, l - m, b + m);
    let border = knob(get, "border", s.border, imperial::BORDERS);
    if border != "none" {
        c.stroke(&around(30.0), 1.0, 0.0, 0.0, if border == "rule" { 3.0 } else { 4.0 }, "");
    }
    if border == "double" || border == "gothic" {
        c.stroke(&around(22.0), 1.0, 0.0, 0.0, 1.5, "");
    }
    if border == "gothic" {
        for (x, y) in [(l - 30.0, t - 30.0), (r + 30.0, t - 30.0), (r + 30.0, b + 30.0), (l - 30.0, b + 30.0)] {
            c.solid("M0,-13 L13,0 L0,13 L-13,0 Z M0,-6 L6,0 L0,6 L-6,0 Z", 1.0, x, y);
        }
    }
    if knob(get, "seal", s.seal, imperial::SEALS) == "wax" {
        // wax pressed onto the foot of the border near its right end, two ribbons hanging from it
        let (x, y) = (r - 60.0, b + if border == "none" { 24.0 } else { 30.0 });
        let ribbons = c.place("M-13,0 L-3,0 L-6,62 L-11.5,55 L-17,62 Z M3,0 L13,0 L17,58 L11.5,51 L6,58 Z", 1.5, x, y, 0.75);
        let wax = c.place(WAX, 1.5, x, y, 0.0);
        let ring = c.place(DOT, 2.4, x, y, 1.0);
        let _ = write!(
            c.out,
            "<path d=\"{ribbons}\" fill=\"#efe3bf\" stroke=\"{ink}\" stroke-width=\"1.5\"/><path d=\"{wax}\" fill=\"#8e1b17\"/><path d=\"{ring}\" fill=\"none\" stroke=\"#5c0f0c\" stroke-width=\"2.5\"/>"
        );
    }
    if border == "none" {
        24.0
    } else {
        4.0
    }
}

/// Draws an order-of-battle chart of `units`, each given as its depth and its fields: every mark just
/// as `render` draws it, in a row with the others of its depth, and joined by a line to the unit it is
/// under. Returns the SVG document, its width and height, and the box of each mark within it as left,
/// top, width and height, for the page to lay a target over each. The top unit's export size sets
/// the picture's, and its look the chart's lines and trappings.
pub fn chart(units: &[Unit]) -> (String, [f64; 2], Vec<[f64; 4]>) {
    let top = units[0].1;
    let look = style(top);
    let marks: Vec<String> = units.iter().map(|u| render(u.1)).collect();
    // each mark's real size is the viewBox of its own drawing
    let shapes: Vec<(usize, [f64; 4])> = units.iter().zip(&marks).map(|(u, m)| (u.0, viewbox(m))).collect();
    let spots = layout(&shapes);
    // how high row `d` reaches: the lines to it turn halfway up the clear ground above it
    let head = |d: usize| shapes.iter().zip(&spots).filter(|(s, _)| s.0 == d).map(|(s, at)| at.1 + s.1[1]).fold(f64::MAX, f64::min);

    // the lines to units that belong to the unit above, and to units attached to it
    let (mut lines, mut attached, mut body, mut boxes) = (String::new(), String::new(), String::new(), vec![]);
    for (i, mark) in marks.iter().enumerate() {
        let ((x, y, spine), b) = (spots[i], shapes[i].1);
        boxes.push([x + b[0], y + b[1], b[2], b[3]]);
        let drawing = &mark[mark.find('>').map_or(0, |at| at + 1)..mark.len() - "</svg>".len()];
        let _ = write!(body, "<g transform=\"translate({},{})\">{drawing}</g>", round(x), round(y));
        if let Some(p) = over(units, i) {
            // From the foot of the frame above down, across, and down to a little above this mark. The line
            // stops as far short of the mark's paint as size marks stand off their frame (9, and the viewBox
            // keeps 4 of it): a line that touched an upright size bar would swallow it. The marks are drawn
            // over the lines, so a line is hidden where it runs behind anything of the mark above, and a pole
            // or an arrow stem that lies along it shows in its own darker ink. A mark hung in a stack is
            // reached the long way: across to the stack's line, down it, and across in the clear ground
            // above the mark. Every line under a unit starts at the same foot, so their patterns keep step.
            let frame = frame_of(units[p].1).0;
            let (mut turn, foot) = (round(head(units[i].0) - DROP / 2.0), round(spots[p].1 + span(&points(frame.d), 100.0).1));
            let to = if units[i].1("attached") == "1" { &mut attached } else { &mut lines };
            let (from, x) = (round(spots[p].0 + 100.0), round(x + 100.0));
            let _ = write!(to, "M{from},{foot} L{from},{turn} ");
            if let Some(s) = spine.map(round) {
                let low = round(y + b[1] - DROP / 2.0);
                let _ = write!(to, "L{s},{turn} L{s},{low} ");
                turn = low;
            }
            let _ = write!(to, "L{x},{turn} L{x},{} ", round(y + b[1] - 5.0));
        }
    }
    let (colour, paper, pattern) = (look.line, look.paper, knob(top, "lines", look.lines, imperial::LINES));
    // The lines to attached units go first. Where one shares its way with a line to a unit's own, as down
    // to the units beside it or down a stack's line, that line is drawn over it on a strip of the paper,
    // so the shared way shows as the unit's own and no dash shows through the gaps of its pattern.
    let mut wires = String::new();
    if !attached.is_empty() {
        wires += &wire(attached.trim_end(), colour, if pattern == "dashed" { "dotted" } else { "dashed" }, paper);
    }
    if !lines.is_empty() {
        if !attached.is_empty() {
            wires += &wire(lines.trim_end(), paper, "strip", paper);
        }
        wires += &wire(lines.trim_end(), colour, pattern, paper);
    }

    // a stack's line can run left of every mark: the widest pattern, barbed wire, reaches 6 either side of it
    let left = spots.iter().filter_map(|s| s.2).fold(f64::MAX, |m, s| m.min(s - 6.0));
    let (x0, y0) = boxes.iter().fold((left, f64::MAX), |m, b| (m.0.min(b[0]), m.1.min(b[1])));
    let (x1, y1) = boxes.iter().fold((f64::MIN, f64::MIN), |m, b| (m.0.max(b[0] + b[2]), m.1.max(b[1] + b[3])));
    let mut c = Canvas { out: String::new(), bb: [x0, y0, x1, y1], ink: look.ink, hand: hand(top, true) };
    let m = decorate(&mut c, top, look);
    let [x0, y0, x1, y1] = [c.bb[0] - m, c.bb[1] - m, c.bb[2] + m, c.bb[3] + m];
    let (w, h, k) = (x1 - x0, y1 - y0, scale(top));
    for b in &mut boxes {
        (b[0], b[1]) = (b[0] - x0, b[1] - y0);
    }
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{} {} {} {}\" width=\"{}\" height=\"{}\" stroke-linejoin=\"miter\" stroke-miterlimit=\"4\"><title>{}</title>{}{wires}{body}</svg>",
        round(x0), round(y0), round(w), round(h), (w * k).round(), (h * k).round(), esc(&describe_chart(units)), c.out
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
/// every other unit as `&sub=`, its depth, and its own fields. The address keeps it packed.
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

/// What a packed link starts with. No field of the forms is named `chart`, so a link from before links
/// were packed, which starts with a field, is read as it stands.
const PACKED: &str = "chart=";

/// The most a packed link may unpack to: far more than a chart of 500 units holds, and far short of
/// what a link that unpacked without end would take of a browser's memory.
const MAX_UNPACKED: usize = 1 << 22;

/// URL-safe base64, which nothing between one browser and another changes in a link.
const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// A link as the address keeps it: deflated, in URL-safe base64. Every unit spells out every field of
/// the form, so a chart's units repeat one another, and its link packs to about a third of its length;
/// a lone mark's gains little.
pub fn pack(link: &str) -> String {
    let mut packed = String::from(PACKED);
    for bytes in miniz_oxide::deflate::compress_to_vec(link.as_bytes(), 9).chunks(3) {
        let n = bytes.iter().fold(0, |n, &b| n << 8 | u32::from(b)) << (8 * (3 - bytes.len()));
        packed.extend((0..=bytes.len()).map(|i| char::from(BASE64[(n >> (18 - 6 * i) & 63) as usize])));
    }
    packed
}

/// A link as `pack` left it, or as it stands when it was never packed. A packed link that is broken,
/// or that unpacks to more than any chart, is no chart at all.
pub fn unpack(link: &str) -> String {
    let Some(packed) = link.strip_prefix(PACKED) else { return link.into() };
    let (mut bytes, mut n, mut bits) = (vec![], 0u32, 0);
    for c in packed.bytes() {
        let Some(v) = BASE64.iter().position(|&b| b == c) else { return String::new() };
        (n, bits) = (n << 6 | v as u32, bits + 6);
        if bits >= 8 {
            bits -= 8;
            bytes.push((n >> bits) as u8);
        }
    }
    miniz_oxide::inflate::decompress_to_vec_with_limit(&bytes, MAX_UNPACKED).ok().and_then(|text| String::from_utf8(text).ok()).unwrap_or_default()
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
        // the sizes of both modes: a mode draws nothing for the other's
        extras.extend(["lone", "troop", "cohort", "alliance", "team", "platoon", "theatre"].map(|s| vec![("size", s)]));
        extras.extend(["0", "30", "90", "180", "225", "330"].map(|d| vec![("direction", d)]));
        // every frame: the fantasy folk, the 40k services, and the NATO frames a look shapes by standing
        let mut looks: Vec<(&str, Vec<(&str, &str)>)> = FRAMES.iter().map(|f| (f.id, vec![("folk", f.id), ("icon", "foot")])).collect();
        looks.extend(imperial::SERVICES.iter().map(|f| (f.id, vec![("mode", "40k"), ("folk", f.id), ("icon", "infantry")])));
        looks.extend(imperial::STANDINGS.iter().map(|s| (s.0, vec![("mode", "40k"), ("style", "app6"), ("standing", s.0), ("icon", "infantry")])));
        for (id, look) in &looks {
            for (stack, command) in [("1", ""), ("1", "1"), ("2", ""), ("4", ""), ("4", "1")] {
                let base = [&look[..], &[("stack", stack), ("command", command), ("status", "expected")]].concat();
                let plain = mark(&base);
                let plain = paths(&plain);
                let frames: Vec<&Vec<(f64, f64)>> = plain.iter().take(stack.parse().unwrap()).map(|p| &p.1[0].0).collect();
                for extra in &extras {
                    let svg = mark(&[&base[..], extra].concat());
                    // the frames are drawn first, and theirs are the corners the picture is cut to fit
                    let (vb, tight, reach) = (check(&svg), painted(&svg, frames.len()), painted(&svg, usize::MAX));
                    let what = format!("{id} stack {stack} command {command:?} with {extra:?}");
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
        let frames = [FRAMES, imperial::SERVICES, imperial::APP6].into_iter().flatten().map(|f| f.d);
        let arts = [ICONS, MOD1, MOD2, imperial::ICONS, imperial::MOD1, imperial::MOD2].into_iter().flatten().flat_map(|a| [a.span, a.stroke, a.fill]);
        let faces = [VELTHOVEN, BLOCKLETTER].into_iter().flatten().map(|g| g.2);
        let drawn = frames.chain(arts).chain(FONT.iter().chain(RUNES).map(|g| g.1)).chain(faces).chain([DOT, RING, WAX]);
        for d in drawn.filter(|d| !d.is_empty()) {
            for tok in d.split(' ') {
                let ok = tok == "Z" || (tok.starts_with(['M', 'L']) && tok[1..].split_once(',').is_some_and(|(x, y)| x.parse::<f64>().is_ok() && y.parse::<f64>().is_ok()));
                assert!(ok, "bad path token {tok:?} in {d:?}");
            }
        }
        // every heading of a picker heads one of its choices, the first its first choice, and they keep the choices' order
        for mode in ["", "40k"] {
            for (name, items) in choices(mode) {
                let at: Option<Vec<usize>> = groups(mode, name).iter().map(|g| items.iter().position(|o| o.0 == g.0)).collect();
                assert!(at.as_ref().is_some_and(|a| a.is_empty() || (a[0] == 0 && a.windows(2).all(|w| w[0] < w[1]))), "{mode:?} {name}: {at:?}");
            }
        }
        let busy = [("labels", "1"), ("name", "Ironguard"), ("throng", "3rd Throng"), ("count", "1,250"), ("command", "1"), ("warband", "1"), ("feint", "1"), ("direction", "135"), ("stack", "3")];
        for mode in ["", "40k"] {
            for (name, items) in choices(mode) {
                for (id, _) in items {
                    let mut pairs = busy.to_vec();
                    pairs.extend([("mode", mode), (name, id)]);
                    check(&mark(&pairs));
                }
            }
        }
        // every look of both modes, with every kind of frame and fill, and its own lines, border, crest and seal among its mode's
        for mode in ["40k", ""] {
            let ids = |key: &str| choices(mode).into_iter().find(|c| c.0 == key).map_or(vec![], |c| c.1.into_iter().map(|o| o.0).collect());
            for look in kit(mode).looks {
                let own = [("lines", look.lines), ("border", look.border), ("crest", look.crest), ("seal", look.seal)];
                assert!(own.iter().all(|(key, id)| ids(key).contains(id)), "{}", look.id);
                for (frames, fill) in [("", "light"), ("app6", "none"), ("service", "dark"), ("plain", "custom")] {
                    let svg = mark(&[&busy[..], &[("mode", mode), ("style", look.id), ("frames", frames), ("fill", fill), ("icon", "mechinf"), ("size", "team")]].concat());
                    check(&svg);
                    assert!(svg.contains(look.ink) || look.outline || fill == "none", "{} {frames} {fill}", look.id);
                }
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
        // the marks the renderer writes itself, and the plain forms it turns typed characters into, all have glyphs,
        // and the runes and both typefaces have a glyph for every letter of the pen, the blackletter for every small
        // letter too, so no label can be written in one lettering only
        for ch in ADJUST.iter().flat_map(|a| a.2.chars()).chain("\"'-".chars()) {
            assert!(FONT.iter().any(|g| g.0 == ch), "the font has no {ch}");
        }
        assert_eq!(FONT.iter().map(|g| g.0).collect::<String>(), RUNES.iter().map(|g| g.0).collect::<String>());
        let has = |face: Face, ch: char| face.iter().any(|g| g.0 == ch && (ch == ' ' || !g.2.is_empty()));
        for ch in FONT.iter().map(|g| g.0).chain([' ']) {
            assert!(has(VELTHOVEN, ch) && has(BLOCKLETTER, ch), "a typeface has no {ch}");
        }
        assert!(('a'..='z').all(|ch| has(VELTHOVEN, ch)));
        // narrow letters take less room than wide ones, and a space takes some
        for hand in [Hand::Pen, Hand::Runes, Hand::Type(VELTHOVEN, false), Hand::Type(BLOCKLETTER, true)] {
            let length = |t| set(t, hand).1;
            assert!(length("III") < length("MMM") && length("M M") > length("MM"));
        }
        // the blackletter keeps a title's small letters, the block capitals make every label capitals
        let set_as = |t, face, caps| set(t, Hand::Type(face, caps)).0;
        assert!(set_as("Cadia", VELTHOVEN, false) != set_as("CADIA", VELTHOVEN, false) && set_as("Cadia", BLOCKLETTER, true) == set_as("CADIA", BLOCKLETTER, true));
        assert_eq!(set_as("Caf\u{e9}", VELTHOVEN, false), set_as("Cafe", VELTHOVEN, false));
        // the fantasy folk write in runes and the Imperial Guard in its typefaces, unless the chart says otherwise,
        // and a mode has no other's own lettering: the Imperial Guard's is no choice for the fantasy folk
        let named = |more: &[(&str, &str)]| mark(&[&[("labels", "1"), ("name", "Ironguard")], more].concat());
        assert_eq!([named(&[]), named(&[("lettering", "imperial")])], [named(&[("lettering", "runes")]), named(&[("lettering", "runes")])]);
        assert_eq!(named(&[("mode", "40k")]), named(&[("mode", "40k"), ("lettering", "imperial")]));
        let grim = ["imperial", "military", "runes"].map(|l| named(&[("mode", "40k"), ("lettering", l)]));
        assert!(grim[0] != grim[1] && grim[1] != grim[2] && grim[0] != grim[2]);
        // the name is the last thing drawn: with the bevelled pen, or filled in, as wedges or as a typeface's letters
        let pen = |svg: &str| paths(svg).last().unwrap().0.contains("bevel");
        assert_eq!(grim.each_ref().map(|svg| pen(svg)), [false, true, false]);
        assert!(choices("").into_iter().any(|c| c == ("lettering", LETTERINGS.to_vec())));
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
        let line = LOOKS[0].line;
        assert_eq!((svg.matches(line).count(), svg.find(line) < svg.find("<g ")), (1, true));
        // the units under 1 and under 7 are the lowest level under a unit that is not the top: each a stack
        let kids = |i: usize| (0..n).filter(|&j| tree[j].0 == Some(i)).collect::<Vec<usize>>();
        let stacked: Vec<bool> = (0..n).map(|i| i > 0 && kids(i).len() > 1 && kids(i).iter().all(|&j| kids(j).is_empty())).collect();
        assert_eq!(stacked.iter().filter(|s| **s).count(), 2);
        for (i, (up, _)) in tree.iter().enumerate() {
            let under = kids(i);
            if let (Some(&first), Some(&last)) = (under.first(), under.last()) {
                assert!((spots[first].0 + spots[last].0 - 2.0 * spots[i].0).abs() < 0.03, "unit {i} does not stand midway over its own");
                let ordered = |w: &[usize]| if stacked[i] { spots[w[0]].0 == spots[w[1]].0 && spots[w[0]].1 < spots[w[1]].1 } else { spots[w[0]].0 < spots[w[1]].0 };
                assert!(under.windows(2).all(ordered), "the units under {i} are out of order");
            }
            let Some(p) = *up else { continue };
            let (top, foot) = (boxes[i][1] + vb[1], boxes[p][1] + boxes[p][3] + vb[1]);
            assert!(top > foot + DROP - 0.01, "unit {i} does not hang below unit {p}");
            // its line: down from the foot of the frame above, across in the clear ground between the rows, and down to just short of its own
            // top; in a stack, all but the first go across to the stack's line, down it, and across in the clear ground above their own mark
            let line = &lines[i - 1].0;
            let (turn, from, to) = (line[1].1, spots[i].0 + 100.0, spots[p].0 + 100.0);
            let mut runs = vec![(to, line[0].1), (to, turn), (from, turn), (from, top - 5.0)];
            if stacked[p] && i - 1 != p {
                runs.splice(2..3, [(line[2].0, turn), (line[2].0, top - DROP / 2.0), (from, top - DROP / 2.0)]);
            }
            assert!(line.len() == runs.len() && line.iter().zip(&runs).all(|(a, b)| (a.0 - b.0).abs() < 0.02 && (a.1 - b.1).abs() < 0.02), "the line of unit {i} runs {line:?}, not {runs:?}");
            assert!(turn < top - 20.0 && turn > foot + 20.0, "the line of unit {i} turns at {turn}, between {foot} and {top}");
            assert!(line.iter().all(|q| q.0 > vb[0] && q.0 < vb[0] + vb[2]), "the line of unit {i} runs out of the picture");
            // no part of it crosses a mark, but for where it leaves the frame above
            for s in line.windows(2) {
                let (l, r, t, b) = (s[0].0.min(s[1].0), s[0].0.max(s[1].0), s[0].1.min(s[1].1), s[0].1.max(s[1].1));
                for (k, m) in boxes.iter().enumerate().filter(|&(k, _)| k != p) {
                    assert!(r < m[0] + vb[0] || l > m[0] + m[2] + vb[0] || b < m[1] + vb[1] || t > m[1] + m[3] + vb[1], "the line of unit {i} crosses unit {k}");
                }
            }
            let frame = FRAMES.iter().find(|f| f.id == maps[p].get("folk").copied().unwrap_or("dwarf")).unwrap();
            let end = line[0].1 - spots[p].1;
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
        // the address keeps a link packed, a chart's in a fraction of its length, and reads a link from before as it stands
        let chart = format!("mode=&style=ledger&{single}{}", "&sub=1&folk=dwarf&icon=foot&name=Ironguard&labels=1&scale=100".repeat(20));
        assert!(pack(&chart).len() < chart.len() / 4);
        for link in ["", "a", "ab", "abc", single, &chart] {
            assert_eq!(unpack(&pack(link)), link);
        }
        assert_eq!(unpack(&chart), chart);
        // a packed link that is broken, or that unpacks to more than any chart, is no chart
        assert_eq!([unpack("chart=AB!"), unpack("chart=AAAA"), unpack(&pack(&"a".repeat(MAX_UNPACKED + 1)))], [""; 3]);
        // depths that make no tree are pulled into one
        let depths: Vec<usize> = from_link("a=1&sub=7&b=2&sub=0&c=3&sub=x&sub=3&d=4").iter().map(|u| u.0).collect();
        assert_eq!(depths, [0, 1, 1, 1, 2]);
        // a link cannot fill a chart past what it holds, and nor can the button
        let mut full = from_link(&"&sub=1".repeat(MAX_UNITS * 3));
        assert_eq!((full.len(), edit(&mut full, 7, "add"), edit(&mut full, 7, "sibling"), full.len()), (MAX_UNITS, 7, 7, MAX_UNITS));
        assert_eq!((edit(&mut full, 7, "cut"), edit(&mut full, 3, "add"), full.len()), (0, 4, MAX_UNITS));
        assert_eq!((edit(&mut full, 7, "cut"), edit(&mut full, 3, "sibling"), full.len()), (0, 5, MAX_UNITS));
    }

    /// A chart of `tree` (each unit's depth and fields), every unit with the chart-wide fields `look` as well.
    fn grim_chart(look: &str, tree: &[(usize, &str)]) -> (String, [f64; 2], Vec<[f64; 4]>, String) {
        let maps: Vec<HashMap<&str, &str>> = tree.iter().map(|u| look.split('&').chain(u.1.split('&')).filter_map(|p| p.split_once('=')).collect()).collect();
        let gets: Vec<_> = maps.iter().map(|m| move |k: &str| m.get(k).copied().unwrap_or("").to_string()).collect();
        let units: Vec<Unit> = tree.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect();
        let (svg, size, boxes) = chart(&units);
        let dressed = dress(&svg, units[0].1);
        (svg, size, boxes, dressed)
    }

    const ARMY: [(usize, &str); 7] = [
        (0, "folk=guard&icon=aquila&size=army&command=1&labels=1&name=4621st Army&commander=Lord General Varnus"),
        (1, "folk=guard&icon=infantry&size=regiment&labels=1&name=Tallarn 22nd"),
        (2, "folk=guard&icon=infantry&size=company&mod2=veteran"),
        (2, "folk=mechanicus&icon=enginseer&size=squad&attached=1"),
        (1, "folk=guard&icon=armour&size=regiment&labels=1&name=Tallarn 3rd Armoured"),
        (2, "folk=guard&icon=armour&size=company&status=bloodied"),
        (1, "folk=xenos&icon=infantry&standing=hostile&size=division&status=expected"),
    ];

    /// The same for the fantasy mode, with a mark of every standing.
    const THRONG: [(usize, &str); 8] = [
        (0, "folk=dwarf&icon=lord&size=army&command=1&labels=1&name=Throng of Duragrim&commander=High Thane Brokk&fill=custom&colour=#c9a227"),
        (1, "folk=dwarf&icon=foot&size=regiment&stack=2&labels=1&name=Hearthguard"),
        (2, "folk=dwarf&icon=foot&size=company&mod2=veteran&fill=medium"),
        (2, "folk=dwarf&icon=smith&size=lone&attached=1"),
        (1, "folk=manling&icon=cavalry&size=regiment&labels=1&name=Westmark Lances&fill=dark"),
        (2, "folk=elf&icon=bows&size=company&standing=neutral&status=bloodied&fill=none"),
        (2, "folk=goblin&icon=beasts&size=band&standing=unknown"),
        (1, "folk=orc&icon=brutes&standing=foe&size=battle&status=expected"),
    ];

    /// A 40k chart wears its look: its trappings lie clear of every mark and inside the picture, a unit
    /// attached to another hangs from a dashed line, and the saved picture lies on the look's paper.
    #[test]
    fn grim_chart_wears_its_look() {
        let bare = "mode=40k&style=munitorum&lines=barbed&crest=none&border=none&seal=none";
        let full = "mode=40k&style=munitorum&lines=barbed&crest=aquila&border=gothic&seal=wax&title=Taros&marking=Vermillion&footer=Only in death does duty end";
        let (plain, ..) = grim_chart(bare, &ARMY);
        let (svg, size, boxes, dressed) = grim_chart(full, &ARMY);
        let vb = viewbox(&svg);
        assert_eq!((vb[2], vb[3], boxes.len()), (round(size[0]), round(size[1]), ARMY.len()));
        assert!(svg.starts_with("<svg ") && svg.ends_with("</g></svg>") && !svg.contains("NaN") && !svg.contains("inf"));
        assert!(boxes.iter().all(|b| b[0] > -0.01 && b[1] > -0.01 && b[0] + b[2] < size[0] + 0.01 && b[1] + b[3] < size[1] + 0.01), "{boxes:?}");
        // the trappings are what the chart has that the bare one has not: the marks and the lines stand where they stood
        let bare = paths(&plain);
        let trappings: Vec<_> = paths(&svg).into_iter().filter(|p| !bare.contains(p)).collect();
        assert!(trappings.len() >= 8, "title, crest, two markings, motto, two rules, studs and seal: {}", trappings.len());
        let marks: Vec<[f64; 4]> = boxes.iter().map(|b| [b[0] + vb[0], b[1] + vb[1], b[0] + b[2] + vb[0], b[1] + b[3] + vb[1]]).collect();
        for (_, subs) in &trappings {
            for &(x, y) in subs.iter().flat_map(|s| &s.0) {
                assert!(x > vb[0] && y > vb[1] && x < vb[0] + vb[2] && y < vb[1] + vb[3], "({x}, {y}) is outside the picture {vb:?}");
                assert!(!marks.iter().any(|m| x > m[0] && x < m[2] && y > m[1] && y < m[3]), "({x}, {y}) lies on a mark");
            }
        }
        // the one attached unit: barbed wire to the others, a dashed line to it, drawn first: the wire lies over it on a
        // strip of the paper where both run down from the Tallarn 22nd
        assert_eq!((svg.matches("stroke-dasharray=\"14 8\"").count(), svg.matches("#8e1b17").count()), (1, 1));
        let pos = |s: &str| svg.find(s).unwrap();
        assert!(pos("stroke-dasharray=\"14 8\"") < pos("stroke=\"#eadcb6\" stroke-width=\"6\"") && pos("stroke=\"#eadcb6\" stroke-width=\"6\"") < pos("<g "));
        // saved, it lies on its paper, which covers the whole picture and a little more
        let at = dressed.find("</title>").unwrap() + 8;
        let ground = &paths(&dressed[at..])[0];
        assert!(ground.0.contains("#eadcb6") && dressed.replacen(&dressed[at..dressed[at..].find("/>").unwrap() + at + 2], "", 1) == svg);
        let corners = &ground.1[0].0;
        assert_eq!((corners[0], corners[2]), ((round(vb[0] - 10.0), round(vb[1] - 10.0)), (round(vb[0] + vb[2] + 10.0), round(vb[1] + vb[3] + 10.0))));
        // a fantasy chart lies on the paper of a look of its own mode, and every crest of either mode is drawn
        assert!(dress(&svg, &|_| String::new()).contains(&format!("Z\" fill=\"{}\"/>", LOOKS[0].paper)));
        for (mode, tree) in [("40k", &ARMY[..]), ("", &THRONG[..])] {
            let drawn = |crest: &str| paths(&grim_chart(&format!("mode={mode}&crest={crest}"), tree).0).len();
            for (crest, _) in choices(mode).into_iter().find(|c| c.0 == "crest").unwrap().1.into_iter().skip(1) {
                assert!(drawn(crest) > drawn("none"), "{mode:?} draws no {crest}");
            }
        }
    }

    /// `cargo test gallery -- --ignored` writes target/gallery.html: every folk against a spread
    /// of options, and a chart in every look, to look over after changing the artwork or the layout.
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
        // every icon, then every mark above and below
        for a in ICONS {
            html += &mark(&[("icon", a.id), ("scale", "70")]);
        }
        html += "<hr style='flex-basis:100%;margin:0;border:0;border-top:1px solid #cdbfa5'>";
        for (m1, m2) in MOD1.iter().map(Some).chain(std::iter::repeat(None)).zip(MOD2) {
            html += &mark(&[("icon", "foot"), ("mod1", m1.map_or("", |a| a.id)), ("mod2", m2.id), ("scale", "70")]);
        }
        for look in LOOKS {
            html += &format!("<p style='flex-basis:100%;margin:0;font:14px sans-serif'>{}</p>", look.label);
            html += &grim_chart(&format!("style={}&title=The Throng of Duragrim&marking=Hold archive&footer=Stone remembers&scale=40", look.id), &THRONG).3;
        }
        html += "<p style='flex-basis:100%;margin:0;font:14px sans-serif'>The first look again, in the other lettering</p>";
        html += &grim_chart("lettering=military&title=The Throng of Duragrim&marking=Hold archive&footer=Stone remembers&scale=40", &THRONG).3;
        std::fs::write("target/gallery.html", html).unwrap();

        // the 40k mode: every icon and every mark in a NATO frame and in the first service's, every
        // service, and the army above in every look
        let mut html = String::from("<body style='margin:8px;background:#777;display:flex;flex-wrap:wrap;gap:10px;align-items:center'>");
        let tile = |pairs: &[(&str, &str)]| {
            let m: HashMap<&str, &str> = pairs.iter().copied().chain([("mode", "40k"), ("scale", "60")]).collect();
            let get = |k: &str| m.get(k).copied().unwrap_or("").to_string();
            dress(&render(&get), &get)
        };
        for a in imperial::ICONS {
            html += &tile(&[("icon", a.id), ("style", "app6")]);
            html += &tile(&[("icon", a.id), ("style", "app6"), ("standing", "hostile")]);
            html += &tile(&[("icon", a.id)]);
        }
        html += "<hr style='flex-basis:100%'>";
        for (m1, m2) in imperial::MOD1.iter().map(Some).chain(std::iter::repeat(None)).zip(imperial::MOD2) {
            html += &tile(&[("icon", "infantry"), ("mod1", m1.map_or("", |a| a.id)), ("mod2", m2.id), ("style", "app6")]);
        }
        html += "<hr style='flex-basis:100%'>";
        for f in imperial::SERVICES {
            html += &tile(&[("folk", f.id), ("icon", "infantry"), ("mod1", "vox"), ("mod2", "veteran"), ("size", "regiment"), ("command", "1")]);
        }
        for look in imperial::STYLES {
            html += &format!("<hr style='flex-basis:100%'><p style='flex-basis:100%;margin:0;font:14px sans-serif;color:#fff'>{}</p>", look.label);
            html += &grim_chart(&format!("mode=40k&style={}&title=Taros Campaign&marking=Vermillion&footer=Only in death does duty end&scale=40", look.id), &ARMY).3;
        }
        for other in ["military", "runes"] {
            html += &format!("<hr style='flex-basis:100%'><p style='flex-basis:100%;margin:0;font:14px sans-serif;color:#fff'>The first look again, in the {other} lettering</p>");
            html += &grim_chart(&format!("mode=40k&lettering={other}&title=Taros Campaign&marking=Vermillion&footer=Only in death does duty end&scale=40"), &ARMY).3;
        }
        std::fs::write("target/gallery40k.html", html).unwrap();
    }
}
