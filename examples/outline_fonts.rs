//! Outlines the typefaces in straight lines, as all the artwork is drawn, and writes them to
//! `src/typefaces.rs`. Run `cargo run --example outline_fonts` after changing a font in `fonts/`.

use std::fmt::Write;
use ttf_parser::{Face, GlyphId, OutlineBuilder};

/// The artwork, for the letters of the pen, `art::FONT`, which every lettering has.
#[path = "../src/art.rs"]
#[allow(dead_code)]
mod art;

/// (the table's name, what it says of itself, the font in `fonts/`, the letters it has beyond the pen's,
/// how tall its capitals stand on the grid, centred on the line)
const FACES: [(&str, &str, &str, &str, f64); 5] = [
    (
        "VELTHOVEN",
        "Velthoven Black, by Creacy Studio, free for personal use: blackletter, for a chart's title, marking\n/// and motto, which keep their letters as they are written.",
        "velthoven/VelthovenBlackRegular-3lDRy.otf",
        "abcdefghijklmnopqrstuvwxyz",
        6.0,
    ),
    (
        "BLOCKLETTER",
        "Blockletter, by Sharkshock, free for personal use: block capitals, for the labels of units. It has\n/// no ±, so that one is its + raised over its -.",
        "blockletter/Blockletter.otf",
        "",
        6.0,
    ),
    (
        "STONECRAFT",
        "Dwarven Stonecraft, by rzy/SD: roughly carved capitals, for the labels and titles of the fantasy\n/// mode. It has no figures and few marks, so those are the pen's, drawn with a broad nib. Its letters\n/// are wide, so they stand 4.8 tall, to take about the room of the pen's.",
        "DWARVESC.TTF",
        "",
        4.8,
    ),
    (
        "GRENZE",
        "Grenze Gotisch SemiBold, by Omnibus-Type, under the SIL Open Font License (OFL-GrenzeGotisch.txt):\n/// blackletter, for the labels and titles of the fantasy mode, which keep their letters as they are written.\n/// Its small letters and figures reach under the line, so it stands 5 tall: in the two lines of a wrapped\n/// label, 13 apart for capitals 11 tall, no small letter then reaches the small letters under it.",
        "grenze-gotisch/GrenzeGotisch-SemiBold.ttf",
        "abcdefghijklmnopqrstuvwxyz",
        5.0,
    ),
    (
        "NORSE",
        "Norse Bold, by Jo\u{eb}l Carrouch\u{e9}, free for personal and commercial use: capitals cut like runes, for the\n/// labels and titles of the fantasy mode.",
        "norse/Norsebold.otf",
        "",
        6.0,
    ),
];

/// How far a straight run may stray from the curve it stands for, in grid units: a capital is 6 tall.
const TOLERANCE: f64 = 0.02;

fn round(v: f64) -> f64 {
    // adding 0 turns -0 into 0
    (v * 100.0).round() / 100.0 + 0.0
}

/// Half the width and half the height of the flat nib that draws a letter of the pen for a font that
/// has not drawn it: its strokes upright as thick as Dwarven Stonecraft's stems, across as its bars.
const NIB: (f64, f64) = (0.8, 0.5);

/// The letter `ch` of the pen, `art::FONT`, drawn with the nib, as rings, and the width of its room.
/// Each stroke is all the nib passes over, a hexagon wound as all the others are, so that where two
/// strokes meet both stay filled. The letter shrinks to stand as tall as a capital, and keeps clear
/// of its neighbours as the font's letters do.
fn broad(ch: char) -> Option<(Vec<Vec<(f64, f64)>>, f64)> {
    let (hx, hy) = NIB;
    let s = (6.0 - 2.0 * hy) / 6.0;
    let mut rings = vec![];
    for line in art::FONT.iter().find(|g| g.0 == ch)?.1.split('M').filter(|l| !l.is_empty()) {
        let at = |(x, y): (&str, &str)| (x.parse::<f64>().unwrap() * s, hy + y.parse::<f64>().unwrap() * s);
        let mut pts: Vec<_> = line.split([' ', 'L']).filter_map(|t| t.split_once(',')).map(at).collect();
        if line.trim_end().ends_with('Z') {
            pts.push(pts[0]);
        }
        for w in pts.windows(2) {
            // from left to right, the nib's corners round the stroke, the way it climbs or falls
            let (a, b) = if w[0].0 <= w[1].0 { (w[0], w[1]) } else { (w[1], w[0]) };
            let c = |p: (f64, f64), x: f64, y: f64| (p.0 + x * hx, p.1 + y * hy);
            rings.push(if b.1 >= a.1 {
                vec![c(a, -1.0, -1.0), c(a, 1.0, -1.0), c(b, 1.0, -1.0), c(b, 1.0, 1.0), c(b, -1.0, 1.0), c(a, -1.0, 1.0)]
            } else {
                vec![c(a, -1.0, -1.0), c(b, -1.0, -1.0), c(b, 1.0, -1.0), c(b, 1.0, 1.0), c(a, 1.0, 1.0), c(a, -1.0, 1.0)]
            });
        }
    }
    let (lo, hi) = rings.iter().flatten().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.0), r.1.max(p.0)));
    for p in rings.iter_mut().flatten() {
        *p = (round(p.0 - lo + 0.1), round(p.1));
    }
    Some((rings, round(hi - lo + 0.7)))
}

/// Gathers the outline of a letter on the grid of `art::FONT`, every curve cut into straight runs.
/// `shift` moves what is outlined next, in the font's own units.
struct Grid {
    scale: f64,
    shift: (f32, f32),
    at: (f64, f64),
    rings: Vec<Vec<(f64, f64)>>,
}

impl Grid {
    fn point(&self, x: f32, y: f32) -> (f64, f64) {
        (f64::from(x + self.shift.0) * self.scale, 6.0 - f64::from(y + self.shift.1) * self.scale)
    }

    fn to(&mut self, p: (f64, f64)) {
        self.at = p;
        let p = (round(p.0), round(p.1));
        let ring = self.rings.last_mut().unwrap();
        if ring.last() != Some(&p) {
            ring.push(p);
        }
    }

    /// A curve `at` (0 to 1) whose second derivative is never longer than `sharp`, in as few even
    /// runs as keep each within TOLERANCE of it: a run strays at most a run's length squared times
    /// that, over 8.
    fn bend(&mut self, sharp: f64, at: impl Fn(f64) -> (f64, f64)) {
        let n = (sharp / 8.0 / TOLERANCE).sqrt().ceil().max(1.0) as usize;
        for i in 1..=n {
            self.to(at(i as f64 / n as f64));
        }
    }
}

impl OutlineBuilder for Grid {
    fn move_to(&mut self, x: f32, y: f32) {
        self.rings.push(vec![]);
        self.line_to(x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.point(x, y);
        self.to(p);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, b, c) = (self.at, self.point(x1, y1), self.point(x, y));
        let sharp = 2.0 * (a.0 - 2.0 * b.0 + c.0).hypot(a.1 - 2.0 * b.1 + c.1);
        self.bend(sharp, |t| {
            let (p, q, r) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
            (p * a.0 + q * b.0 + r * c.0, p * a.1 + q * b.1 + r * c.1)
        });
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b, c, d) = (self.at, self.point(x1, y1), self.point(x2, y2), self.point(x, y));
        let sharp = 6.0 * (a.0 - 2.0 * b.0 + c.0).hypot(a.1 - 2.0 * b.1 + c.1).max((b.0 - 2.0 * c.0 + d.0).hypot(b.1 - 2.0 * c.1 + d.1));
        self.bend(sharp, |t| {
            let (p, q, r, s) = ((1.0 - t).powi(3), 3.0 * t * (1.0 - t).powi(2), 3.0 * t * t * (1.0 - t), t.powi(3));
            (p * a.0 + q * b.0 + r * c.0 + s * d.0, p * a.1 + q * b.1 + r * c.1 + s * d.1)
        });
    }

    fn close(&mut self) {
        // a last point back on the first is the closing run's own
        let ring = self.rings.last_mut().unwrap();
        if ring.len() > 1 && ring.first() == ring.last() {
            ring.pop();
        }
    }
}

fn main() {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut out = String::from(
        "//! The typefaces, outlined in straight lines as all the artwork is drawn, on the grid of `art::FONT`:
//! capitals 6 tall, y = 0 their top and 6 their foot, unless a face says it stands smaller, centred on
//! the line, and x = 0 where a letter's room starts. Each letter is (the letter, the width of its
//! room, its outline), filled by the nonzero rule as the font is. Written by `cargo run --example
//! outline_fonts` from the fonts in `fonts/`, each curve cut into runs that stray at most 0.02 from
//! it: not to be edited by hand.
",
    );
    for (name, about, file, more, cap) in FACES {
        let data = std::fs::read(format!("{root}/fonts/{file}")).unwrap_or_else(|e| panic!("fonts/{file}: {e}"));
        let face = Face::parse(&data, 0).unwrap();
        // a font may give a letter it has not drawn an empty glyph: Blockletter's ± is one
        let glyph = |ch: char| face.glyph_index(ch).filter(|&g| ch == ' ' || face.glyph_bounding_box(g).is_some());
        let bounds = |g: GlyphId| face.glyph_bounding_box(g).unwrap();
        // the size that stands its H 6 tall
        let scale = 6.0 / f64::from(bounds(glyph('H').unwrap()).y_max);
        let _ = write!(out, "\n/// {about}\n#[rustfmt::skip]\npub const {name}: &[(char, f64, &str)] = &[\n");
        for ch in std::iter::once(' ').chain(art::FONT.iter().map(|g| g.0)).chain(more.chars()) {
            // a letter is outlined from glyphs of the font, each moved by so much in the font's units
            let parts = match (glyph(ch), glyph('+'), glyph('-')) {
                (Some(g), ..) => vec![(g, (0.0, 0.0))],
                // the + raised and the - lowered under it, half a bar's width clear, the two standing
                // as high and as low of the +'s middle
                (None, Some(plus), Some(minus)) if ch == '±' => {
                    let (p, m) = (bounds(plus), bounds(minus));
                    let f = f32::from;
                    let mid = (f(p.y_min) + f(p.y_max)) / 2.0;
                    let half = (f(p.y_max) - f(p.y_min) + 1.5 * (f(m.y_max) - f(m.y_min))) / 2.0;
                    let across = (f(p.x_min) + f(p.x_max) - f(m.x_min) - f(m.x_max)) / 2.0;
                    vec![(plus, (0.0, mid + half - f(p.y_max))), (minus, (across, mid - half - f(m.y_min)))]
                }
                _ => vec![],
            };
            let (rings, room) = if let Some(&(first, _)) = parts.first() {
                let mut grid = Grid { scale, shift: (0.0, 0.0), at: (0.0, 0.0), rings: vec![] };
                for &(g, shift) in &parts {
                    grid.shift = shift;
                    face.outline_glyph(g, &mut grid);
                }
                let room = round(f64::from(face.glyph_hor_advance(first).unwrap()) * scale);
                match (name, ch) {
                    // Blockletter's 1 is its I, a bare bar, so "111" reads as an echelon and "1ST" as "IST": it
                    // gets a beak to the left of its top, as deep as the bar is wide and half as long
                    ("BLOCKLETTER", '1') => {
                        let (x0, x1) = grid.rings[0].iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.0), r.1.max(p.0)));
                        let (bar, beak) = (x1 - x0, round((x1 - x0) / 2.0 + 0.04));
                        let ring = vec![(x0, 0.0), (x1 + beak, 0.0), (x1 + beak, 6.0), (x0 + beak, 6.0), (x0 + beak, bar), (x0, bar)];
                        (vec![ring], round(room + beak))
                    }
                    _ => (grid.rings, room),
                }
            } else {
                // one the font has not drawn is the pen's
                broad(ch).unwrap_or_else(|| panic!("fonts/{file} has no {ch:?}"))
            };
            // outlined 6 tall, then set as tall as the face stands
            let (k, top) = (cap / 6.0, (6.0 - cap) / 2.0);
            let mut d = String::new();
            for ring in rings.iter().filter(|r| r.len() > 2) {
                for (i, p) in ring.iter().enumerate() {
                    let _ = write!(d, "{}{},{} ", if i == 0 { 'M' } else { 'L' }, round(p.0 * k), round(top + p.1 * k));
                }
                d += "Z ";
            }
            let room = round(room * k);
            // a whole width written as 6.0, as Rust reads a float
            let _ = writeln!(out, "    ({ch:?}, {room:?}, {:?}),", d.trim_end());
        }
        out += "];\n";
    }
    std::fs::write(format!("{root}/src/typefaces.rs"), out).unwrap();
}
