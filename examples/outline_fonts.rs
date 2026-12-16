//! Outlines the 40k mode's two typefaces in straight lines, as all the artwork is drawn, and writes
//! them to `src/typefaces.rs`. Run `cargo run --example outline_fonts` after changing a font in `fonts/`.

use std::fmt::Write;
use ttf_parser::{Face, GlyphId, OutlineBuilder};

/// The letters of the pen, `art::FONT`, which every lettering has.
const PEN: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.,-+/()':!?&\";#%*=±";

/// (the table's name, what it says of itself, the font in `fonts/`, the letters it has beyond the pen's)
const FACES: [(&str, &str, &str, &str); 2] = [
    (
        "VELTHOVEN",
        "Velthoven Black, by Creacy Studio, free for personal use: blackletter, for a chart's title, marking\n/// and motto, which keep their letters as they are written.",
        "velthoven/VelthovenBlackRegular-3lDRy.otf",
        "abcdefghijklmnopqrstuvwxyz",
    ),
    (
        "BLOCKLETTER",
        "Blockletter, by Sharkshock, free for personal use: block capitals, for the labels of units. It has\n/// no ±, so that one is its + raised over its -.",
        "blockletter/Blockletter.otf",
        "",
    ),
];

/// How far a straight run may stray from the curve it stands for, in grid units: a capital is 6 tall.
const TOLERANCE: f64 = 0.02;

fn round(v: f64) -> f64 {
    // adding 0 turns -0 into 0
    (v * 100.0).round() / 100.0 + 0.0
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
        "//! The 40k mode's two typefaces, outlined in straight lines as all the artwork is drawn, on the grid
//! of `art::FONT`: capitals 6 tall, y = 0 their top and 6 their foot, and x = 0 where a letter's room
//! starts. Each letter is (the letter, the width of its room, its outline), filled by the nonzero rule
//! as the font is. Written by `cargo run --example outline_fonts` from the fonts in `fonts/`, each
//! curve cut into runs that stray at most 0.02 from it: not to be edited by hand.
",
    );
    for (name, about, file, more) in FACES {
        let data = std::fs::read(format!("{root}/fonts/{file}")).unwrap_or_else(|e| panic!("fonts/{file}: {e}"));
        let face = Face::parse(&data, 0).unwrap();
        // a font may give a letter it has not drawn an empty glyph: Blockletter's ± is one
        let glyph = |ch: char| face.glyph_index(ch).filter(|&g| ch == ' ' || face.glyph_bounding_box(g).is_some());
        let bounds = |g: GlyphId| face.glyph_bounding_box(g).unwrap();
        // the size that stands its H 6 tall
        let scale = 6.0 / f64::from(bounds(glyph('H').unwrap()).y_max);
        let _ = write!(out, "\n/// {about}\n#[rustfmt::skip]\npub const {name}: &[(char, f64, &str)] = &[\n");
        for ch in format!(" {PEN}{more}").chars() {
            // a letter is outlined from glyphs of the font, each moved by so much in the font's units
            let parts = match glyph(ch) {
                Some(g) => vec![(g, (0.0, 0.0))],
                // the + raised and the - lowered under it, half a bar's width clear, the two standing
                // as high and as low of the +'s middle
                None if ch == '±' => {
                    let (plus, minus) = (glyph('+').unwrap(), glyph('-').unwrap());
                    let (p, m) = (bounds(plus), bounds(minus));
                    let f = f32::from;
                    let mid = (f(p.y_min) + f(p.y_max)) / 2.0;
                    let half = (f(p.y_max) - f(p.y_min) + 1.5 * (f(m.y_max) - f(m.y_min))) / 2.0;
                    let across = (f(p.x_min) + f(p.x_max) - f(m.x_min) - f(m.x_max)) / 2.0;
                    vec![(plus, (0.0, mid + half - f(p.y_max))), (minus, (across, mid - half - f(m.y_min)))]
                }
                None => panic!("fonts/{file} has no {ch:?}"),
            };
            let mut grid = Grid { scale, shift: (0.0, 0.0), at: (0.0, 0.0), rings: vec![] };
            for &(g, shift) in &parts {
                grid.shift = shift;
                face.outline_glyph(g, &mut grid);
            }
            let mut d = String::new();
            for ring in grid.rings.iter().filter(|r| r.len() > 2) {
                for (i, p) in ring.iter().enumerate() {
                    let _ = write!(d, "{}{},{} ", if i == 0 { 'M' } else { 'L' }, p.0, p.1);
                }
                d += "Z ";
            }
            let room = round(f64::from(face.glyph_hor_advance(parts[0].0).unwrap()) * scale);
            let _ = writeln!(out, "    ({ch:?}, {room}, {:?}),", d.trim_end());
        }
        out += "];\n";
    }
    std::fs::write(format!("{root}/src/typefaces.rs"), out).unwrap();
}
