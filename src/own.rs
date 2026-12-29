//! A unit's own device: a path in the art's grammar (`Mx,y`, `Lx,y`, `Z`) that a field holds,
//! drawn on the pad, pasted from another program's SVG or traced from a picture. A subpath that
//! closes is solid, one left open is a stroke. Nothing here draws: `parse` reads a field into paths
//! `Canvas::place` reads, and `import` and `trace` write devices that fit a field.

use std::fmt::Write;

/// Most points a device keeps.
pub const MAX_POINTS: usize = 150;
/// Most subpaths a device keeps.
pub const MAX_SUBPATHS: usize = 12;
/// Most letters a device that `import` or `trace` writes may take: a field's `maxlength`.
pub const MAX_LETTERS: usize = 1200;

/// Longest `d` that `import` reads: a pasted path past it is refused before anything is cut.
const MAX_IMPORT: usize = 200_000;
/// Farthest from the origin a typed point may lie: past it a point is dropped, so that no box sum overflows.
const FAR: f64 = 1e6;
/// Straight runs each curve of a pasted path is cut into.
// shortcut: a fixed count, fine at 0 to 99 once thinned; cut by curvature, as `Grid::bend` in examples/outline_fonts.rs does, if devices get finer.
const RUNS: usize = 16;
/// Most points of one subpath that the thinning works on: past it every second, third... is taken first.
// shortcut: bounds the thinning's worst case, quadratic in this; a raster that big is noise anyway.
const MAX_RING: usize = 4096;

/// A point.
type P = (f64, f64);

/// One subpath: its points in order, and whether it closes (and so is filled).
#[derive(Clone)]
struct Sub {
    pts: Vec<P>,
    closed: bool,
}

impl Sub {
    /// Whether it draws anything: a solid needs three points, a stroke two.
    fn draws(&self) -> bool {
        self.pts.len() >= if self.closed { 3 } else { 2 }
    }

    /// Width plus height of its bounding box: the smallest are dropped first.
    fn extent(&self) -> f64 {
        let [x0, y0, x1, y1] = bounds(std::slice::from_ref(self));
        x1 - x0 + y1 - y0
    }

    /// The same subpath thinned by Ramer–Douglas–Peucker: no dropped point lay more than `tol` off.
    fn thin(&self, tol: f64) -> Sub {
        let mut pts = self.pts.clone();
        // a ring runs back to its first point, so the closing run is thinned too
        if let (true, Some(&p)) = (self.closed, self.pts.first()) {
            pts.push(p);
        }
        let mut keep = vec![false; pts.len()];
        let last = pts.len().saturating_sub(1);
        if let Some(k) = keep.first_mut() {
            *k = true;
        }
        if let Some(k) = keep.last_mut() {
            *k = true;
        }
        let mut todo = vec![(0, last)];
        while let Some((a, b)) = todo.pop() {
            let (Some(&pa), Some(&pb)) = (pts.get(a), pts.get(b)) else { continue };
            let far = (a + 1..b).filter_map(|i| Some((off(*pts.get(i)?, pa, pb), i))).max_by(|x, y| x.0.total_cmp(&y.0));
            if let Some((_, i)) = far.filter(|f| f.0 > tol) {
                if let Some(k) = keep.get_mut(i) {
                    *k = true;
                }
                todo.push((a, i));
                todo.push((i, b));
            }
        }
        let mut pts: Vec<P> = pts.into_iter().zip(keep).filter(|k| k.1).map(|k| k.0).collect();
        if self.closed {
            pts.pop();
        }
        Sub { pts, closed: self.closed }
    }
}

/// How far `p` lies from the segment `a`-`b`.
fn off(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dx * dx + dy * dy;
    let t = if l > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l).clamp(0.0, 1.0) } else { 0.0 };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// Bounding box of every point of `subs`: left, top, right, bottom (right below left when there are none).
fn bounds(subs: &[Sub]) -> [f64; 4] {
    subs.iter().flat_map(|s| &s.pts).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)])
}

/// `subs` written as one path, `Mx,y Lx,y ... Z`, one space between tokens.
fn write(subs: &[Sub]) -> String {
    let mut out = String::new();
    for s in subs {
        for (i, p) in s.pts.iter().enumerate() {
            let _ = write!(out, "{}{},{} ", if i == 0 { 'M' } else { 'L' }, p.0, p.1);
        }
        if s.closed {
            out.push_str("Z ");
        }
    }
    out.truncate(out.trim_end().len());
    out
}

/// Device `d`, as a field holds it, fitted with its shape kept into a box `w` by `h` centred on
/// (0, 0): its closed subpaths, which are filled, and its open ones, which are stroked. Both are
/// empty when nothing could be read, as for a picture or a `picture:` reference. The points are
/// fitted to the box itself: a caller that strokes gives a box smaller by the stroke's width.
/// A device all in one line across or down is fitted by its length alone; one that is a single
/// point, or no larger than one, is nothing.
pub fn parse(d: &str, w: f64, h: f64) -> (String, String) {
    let t = d.trim_start();
    if t.starts_with("data:") || t.starts_with("picture:") || !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) {
        return Default::default();
    }
    let mut subs: Vec<Sub> = vec![];
    // whether the last subpath takes more points: not after a Z, nor after an M that could not be read
    let mut open = false;
    let mut n = 0;
    let starts: Vec<usize> = d.char_indices().filter(|c| matches!(c.1, 'M' | 'L' | 'Z')).map(|c| c.0).collect();
    for (k, &a) in starts.iter().enumerate() {
        let tok = d.get(a..*starts.get(k + 1).unwrap_or(&d.len())).unwrap_or("");
        let (Some(letter), Some(rest)) = (tok.chars().next(), tok.get(1..)) else { continue };
        if letter == 'Z' {
            if let (true, Some(s)) = (open, subs.last_mut()) {
                s.closed = true;
            }
            open = false;
            continue;
        }
        let mut nums = rest.split(|c: char| c == ',' || c.is_whitespace()).filter(|t| !t.is_empty()).map(|t| t.parse::<f64>().ok().filter(|v| v.is_finite() && v.abs() <= FAR));
        let p = match (nums.next(), nums.next(), nums.next()) {
            (Some(Some(x)), Some(Some(y)), None) => (x, y),
            _ => {
                open &= letter == 'L';
                continue;
            }
        };
        if n >= MAX_POINTS {
            break;
        }
        if letter == 'M' || !open {
            if subs.len() >= MAX_SUBPATHS {
                break;
            }
            subs.push(Sub { pts: vec![], closed: false });
            open = true;
        }
        if let Some(s) = subs.last_mut() {
            s.pts.push(p);
            n += 1;
        }
    }
    for s in &mut subs {
        s.closed &= s.pts.len() >= 3;
    }
    subs.retain(Sub::draws);
    let [x0, y0, x1, y1] = bounds(&subs);
    let (bw, bh) = (x1 - x0, y1 - y0);
    let s = match (bw > 1e-9, bh > 1e-9) {
        (true, true) => (w / bw).min(h / bh),
        (true, false) => w / bw,
        (false, true) => h / bh,
        _ => return Default::default(),
    };
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    // the + 0.0 turns -0 into 0
    let r = |v: f64| (v * s * 100.0).round() / 100.0 + 0.0;
    for sub in &mut subs {
        for p in &mut sub.pts {
            *p = (r(p.0 - cx), r(p.1 - cy));
        }
    }
    let (solid, strokes): (Vec<Sub>, Vec<Sub>) = subs.into_iter().partition(|s| s.closed);
    (write(&solid), write(&strokes))
}

/// `subs` in any units made a device that fits a field: fitted with its shape kept into whole
/// numbers from 0 to 99, its smallest subpaths dropped past MAX_SUBPATHS, and thinned more and more
/// until it holds MAX_POINTS points and MAX_LETTERS letters at most. The thinning starts at `grain`,
/// in the units of `subs`: what a step of the source is worth ignoring (half a pixel for a picture,
/// whose outlines are stairs). `none` is the sentence for when nothing is left.
fn finish(mut subs: Vec<Sub>, grain: f64, none: &str) -> Result<String, String> {
    subs.retain(Sub::draws);
    if subs.len() > MAX_SUBPATHS {
        let mut size: Vec<(f64, usize)> = subs.iter().map(Sub::extent).zip(0..).collect();
        size.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut keep = vec![false; subs.len()];
        for &(_, i) in size.iter().take(MAX_SUBPATHS) {
            if let Some(k) = keep.get_mut(i) {
                *k = true;
            }
        }
        let mut keep = keep.into_iter();
        subs.retain(|_| keep.next().unwrap_or(false));
    }
    let [x0, y0, x1, y1] = bounds(&subs);
    let size = (x1 - x0).max(y1 - y0);
    if !(size > 0.0 && size.is_finite()) {
        return Err(none.into());
    }
    let s = 99.0 / size;
    let (ox, oy) = ((99.0 - (x1 - x0) * s) / 2.0, (99.0 - (y1 - y0) * s) / 2.0);
    for sub in &mut subs {
        let mut last = (f64::MAX, f64::MAX);
        // points closer than a quarter of a unit to the one before are dropped before the thinning
        sub.pts = sub.pts.iter().map(|p| ((p.0 - x0) * s + ox, (p.1 - y0) * s + oy)).filter(|&p| {
            let far = (p.0 - last.0).hypot(p.1 - last.1) >= 0.25;
            if far {
                last = p;
            }
            far
        }).collect();
        if sub.pts.len() > MAX_RING {
            let step = sub.pts.len().div_ceil(MAX_RING);
            sub.pts = sub.pts.iter().step_by(step).copied().collect();
        }
    }
    let mut tol = grain * s;
    // past the box's diagonal every subpath is down to its ends, which always fit
    while tol < 300.0 {
        let mut thin: Vec<Sub> = subs.iter().map(|s| s.thin(tol)).collect();
        for sub in &mut thin {
            for p in &mut sub.pts {
                *p = (p.0.round().clamp(0.0, 99.0) + 0.0, p.1.round().clamp(0.0, 99.0) + 0.0);
            }
            sub.pts.dedup();
            if sub.closed && sub.pts.len() > 1 && sub.pts.first() == sub.pts.last() {
                sub.pts.pop();
            }
        }
        thin.retain(Sub::draws);
        let text = write(&thin);
        if thin.is_empty() {
            break;
        }
        if thin.iter().map(|s| s.pts.len()).sum::<usize>() <= MAX_POINTS && text.len() <= MAX_LETTERS {
            return Ok(text);
        }
        tol = if tol < 0.25 { 0.25 } else { tol * 1.5 };
    }
    Err(none.into())
}

/// Reads the numbers and command letters of an SVG path's `d`.
struct Reader<'a> {
    s: &'a [u8],
    i: usize,
}

impl Reader<'_> {
    /// Steps over white space and commas.
    fn skip(&mut self) {
        while matches!(self.s.get(self.i), Some(b' ' | b'\t' | b'\n' | b'\r' | b'\x0c' | b',')) {
            self.i += 1;
        }
    }

    /// Steps over digits, saying whether there were any.
    fn digits(&mut self) -> bool {
        let a = self.i;
        while self.s.get(self.i).is_some_and(u8::is_ascii_digit) {
            self.i += 1;
        }
        self.i > a
    }

    /// The next number in any form SVG allows (`-.5`, `1e-3`, `.5.5` as two), if it is one and finite.
    fn number(&mut self) -> Option<f64> {
        self.skip();
        let start = self.i;
        if matches!(self.s.get(self.i), Some(b'+' | b'-')) {
            self.i += 1;
        }
        let whole = self.digits();
        let frac = self.s.get(self.i) == Some(&b'.') && {
            self.i += 1;
            self.digits()
        };
        if !whole && !frac {
            return None;
        }
        if matches!(self.s.get(self.i), Some(b'e' | b'E')) {
            let back = self.i;
            self.i += 1;
            if matches!(self.s.get(self.i), Some(b'+' | b'-')) {
                self.i += 1;
            }
            if !self.digits() {
                self.i = back;
            }
        }
        let v: f64 = std::str::from_utf8(self.s.get(start..self.i)?).ok()?.parse().ok()?;
        v.is_finite().then_some(v)
    }
}

/// Where a pasted path's pen stands, and what it has drawn.
struct Pen {
    subs: Vec<Sub>,
    /// Whether the last subpath takes more points.
    open: bool,
    at: P,
    /// Where the subpath began: a Z takes the pen back there.
    start: P,
}

impl Pen {
    /// A straight run to `p`; after a Z, a new subpath from where the last one began.
    fn to(&mut self, p: P) {
        if !(p.0.is_finite() && p.1.is_finite()) {
            return;
        }
        if !self.open {
            self.subs.push(Sub { pts: vec![self.at], closed: false });
            self.open = true;
        }
        if let Some(s) = self.subs.last_mut() {
            s.pts.push(p);
        }
        self.at = p;
    }

    /// A curve from where the pen stands along `at` (0 to 1), cut into RUNS straight runs.
    fn bend(&mut self, at: impl Fn(f64) -> P) {
        for i in 1..=RUNS {
            self.to(at(i as f64 / RUNS as f64));
        }
    }
}

/// The `d` of an SVG path as other programs write it, made a device that fits a field: absolute
/// and relative M, L, H, V, Z, C, S, Q and T, curves cut into straight runs, then fitted into whole
/// numbers from 0 to 99 and thinned to the caps. Arcs are refused. Like a browser, it reads up to
/// the first thing that is not a path and keeps what came before. Errs with a sentence the page
/// can show when nothing usable is left.
pub fn import(d: &str) -> Result<String, String> {
    if d.len() > MAX_IMPORT {
        return Err(format!("That path is too long. Paths can have up to {} characters.", crate::symbol::thousands(MAX_IMPORT as u64)));
    }
    let mut r = Reader { s: d.as_bytes(), i: 0 };
    let mut pen = Pen { subs: vec![], open: false, at: (0.0, 0.0), start: (0.0, 0.0) };
    let mut cmd = 0u8;
    // the last control point of a C or S (b'C') or of a Q or T (b'Q'), which an S or a T mirrors
    let mut ctrl: Option<(u8, P)> = None;
    'read: loop {
        r.skip();
        let Some(&c) = r.s.get(r.i) else { break };
        if c.is_ascii_alphabetic() {
            r.i += 1;
            match c {
                b'A' | b'a' => return Err("That path has arcs (A), which can't be turned into straight lines here. Convert them to curves or lines first.".into()),
                b'Z' | b'z' => {
                    if let (true, Some(s)) = (pen.open, pen.subs.last_mut()) {
                        s.closed = true;
                    }
                    pen.open = false;
                    pen.at = pen.start;
                    ctrl = None;
                    cmd = 0;
                    continue;
                }
                b'M' | b'm' | b'L' | b'l' | b'H' | b'h' | b'V' | b'v' | b'C' | b'c' | b'S' | b's' | b'Q' | b'q' | b'T' | b't' => cmd = c,
                _ => break,
            }
        }
        let n = match cmd.to_ascii_uppercase() {
            b'H' | b'V' => 1,
            b'M' | b'L' | b'T' => 2,
            b'Q' | b'S' => 4,
            b'C' => 6,
            _ => break,
        };
        let mut v = [0.0; 6];
        for k in v.iter_mut().take(n) {
            match r.number() {
                Some(x) => *k = x,
                None => break 'read,
            }
        }
        let at = pen.at;
        let base = if cmd.is_ascii_lowercase() { at } else { (0.0, 0.0) };
        let pt = |i: usize| (base.0 + v[i], base.1 + v[i + 1]);
        let mirror = |kind: u8| match ctrl {
            Some((k, c)) if k == kind => (2.0 * at.0 - c.0, 2.0 * at.1 - c.1),
            _ => at,
        };
        let mut next = None;
        match cmd.to_ascii_uppercase() {
            b'M' => {
                let p = pt(0);
                if p.0.is_finite() && p.1.is_finite() {
                    pen.subs.push(Sub { pts: vec![p], closed: false });
                    pen.open = true;
                    pen.at = p;
                    pen.start = p;
                }
                // pairs after an M draw lines
                cmd = if cmd == b'm' { b'l' } else { b'L' };
            }
            b'L' => pen.to(pt(0)),
            b'H' => pen.to((base.0 + v[0], at.1)),
            b'V' => pen.to((at.0, base.1 + v[0])),
            b'C' | b'S' => {
                let (b, c, p) = if cmd.eq_ignore_ascii_case(&b'C') { (pt(0), pt(2), pt(4)) } else { (mirror(b'C'), pt(0), pt(2)) };
                pen.bend(|t| {
                    let (k0, k1, k2, k3) = ((1.0 - t).powi(3), 3.0 * t * (1.0 - t).powi(2), 3.0 * t * t * (1.0 - t), t.powi(3));
                    (k0 * at.0 + k1 * b.0 + k2 * c.0 + k3 * p.0, k0 * at.1 + k1 * b.1 + k2 * c.1 + k3 * p.1)
                });
                next = Some((b'C', c));
            }
            _ => {
                let (b, p) = if cmd.eq_ignore_ascii_case(&b'Q') { (pt(0), pt(2)) } else { (mirror(b'Q'), pt(0)) };
                pen.bend(|t| {
                    let (k0, k1, k2) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
                    (k0 * at.0 + k1 * b.0 + k2 * p.0, k0 * at.1 + k1 * b.1 + k2 * p.1)
                });
                next = Some((b'Q', b));
            }
        }
        ctrl = next;
    }
    finish(pen.subs, 0.0, "Nothing in that path could be drawn. It needs at least one line, using M, L, H, V, C, S, Q, T or Z.")
}

/// A picture's pixels, four bytes each (red, green, blue, opacity), row by row, traced into a
/// device that fits a field: the outlines of its dark shapes on a light ground, holes too (a hole
/// is one more closed subpath, which the even-odd fill leaves empty). Shapes that touch only at a
/// corner are traced apart. Errs with a sentence for a picture with nothing dark in it, one dark
/// all over, or pixels that do not match its size.
pub fn trace(rgba: &[u8], width: usize, height: usize) -> Result<String, String> {
    if width.checked_mul(height).and_then(|n| n.checked_mul(4)) != Some(rgba.len()) {
        return Err("This image couldn't be read. Try another file.".into());
    }
    // a pixel is dark when, laid on white, it is darker than middle grey
    // shortcut: one fixed threshold; a slider or Otsu's method if scans on grey paper come out blotched
    let dark: Vec<bool> = rgba
        .chunks_exact(4)
        .map(|p| {
            let (r, g, b, a) = (p[0] as f64, p[1] as f64, p[2] as f64, p[3] as f64 / 255.0);
            (0.299 * r + 0.587 * g + 0.114 * b) * a + 255.0 * (1.0 - a) < 128.0
        })
        .collect();
    let many = dark.iter().filter(|&&d| d).count();
    if many == 0 {
        return Err("This image has nothing dark to trace. Tracing needs dark shapes on a light background.".into());
    }
    if many == dark.len() {
        return Err("This image is dark all over. Tracing needs dark shapes on a light background.".into());
    }
    let at = |x: usize, y: usize| x < width && y < height && dark.get(y * width + x) == Some(&true);
    // the pixels' corners, each with the sides leaving it that part dark from light, dark on their
    // right: bit 0 rightward, 1 down, 2 leftward, 3 up
    let wv = width + 1;
    let mut out = vec![0u8; wv * (height + 1)];
    let mut mark = |v: usize, bit: u8| {
        if let Some(o) = out.get_mut(v) {
            *o |= bit;
        }
    };
    for y in 0..height {
        for x in 0..width {
            if at(x, y) {
                if y == 0 || !at(x, y - 1) {
                    mark(y * wv + x, 1);
                }
                if !at(x + 1, y) {
                    mark(y * wv + x + 1, 2);
                }
                if !at(x, y + 1) {
                    mark((y + 1) * wv + x + 1, 4);
                }
                if x == 0 || !at(x - 1, y) {
                    mark((y + 1) * wv + x, 8);
                }
            }
        }
    }
    let mut rings = vec![];
    for v0 in 0..out.len() {
        while out.get(v0).is_some_and(|&o| o != 0) {
            let (mut v, mut dir, mut first) = (v0, None::<usize>, None);
            let mut pts = vec![];
            loop {
                let bits = out.get(v).copied().unwrap_or(0);
                let has = |d: &usize| bits >> d & 1 == 1;
                // turning right first keeps dark pixels that meet at a corner apart
                let next = match dir {
                    None => (0..4).find(has),
                    Some(d) => [(d + 1) % 4, d, (d + 3) % 4].into_iter().find(has),
                };
                let Some(n) = next else { break };
                if dir != Some(n) {
                    pts.push(((v % wv) as f64, (v / wv) as f64));
                }
                first = first.or(Some(n));
                if let Some(o) = out.get_mut(v) {
                    *o &= !(1 << n);
                }
                v = match n {
                    0 => v + 1,
                    1 => v + wv,
                    2 => v.wrapping_sub(1),
                    _ => v.wrapping_sub(wv),
                };
                dir = Some(n);
                if v == v0 {
                    break;
                }
            }
            // the first corner is none when the ring comes back the way it set out
            if dir == first && !pts.is_empty() {
                pts.remove(0);
            }
            rings.push(Sub { pts, closed: true });
        }
    }
    finish(rings, 0.5, "Nothing in this image was large enough to trace.")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `d` is a device that fits a field: whole numbers from 0 to 99, within every cap.
    fn fits(d: &str) -> bool {
        let toks: Vec<&str> = d.split(' ').collect();
        let good = toks.iter().all(|t| {
            *t == "Z"
                || (t.starts_with('M') || t.starts_with('L'))
                    && t.get(1..).and_then(|r| r.split_once(',')).is_some_and(|(x, y)| [x, y].iter().all(|v| v.parse::<u8>().is_ok_and(|v| v <= 99)))
        });
        good && d.len() <= MAX_LETTERS && toks.iter().filter(|t| t.starts_with(['M', 'L'])).count() <= MAX_POINTS && toks.iter().filter(|t| t.starts_with('M')).count() <= MAX_SUBPATHS
    }

    /// Whether `d` holds nothing but tokens `Mx,y`, `Lx,y` and `Z` of finite numbers.
    fn inert(d: &str) -> bool {
        d.is_empty()
            || d.split(' ').all(|t| {
                t == "Z" || (t.starts_with('M') || t.starts_with('L')) && t.get(1..).and_then(|r| r.split_once(',')).is_some_and(|(x, y)| [x, y].iter().all(|v| v.parse::<f64>().is_ok_and(f64::is_finite)))
            })
    }

    /// Rules of import and trace that other programs' files and scans rely on.
    #[test]
    fn import_and_trace_keep_their_rules() {
        // an S mirrors a C and no Q, and nothing from before a Z
        assert_eq!(import("M0 0 Q20 40 40 0 S70 -40 80 0"), import("M0 0 Q20 40 40 0 C40 0 70 -40 80 0"));
        assert_eq!(import("M0 0 C0 40 40 40 40 0 z S70 -40 80 0"), import("M0 0 C0 40 40 40 40 0 z C0 0 70 -40 80 0"));
        // grey, green and orange paper is light, dark red and blue ink is dark: the eye sees green best and blue least
        let shade = |paper: [u8; 4], ink: [u8; 4]| trace(&(0..400).flat_map(|i| if (5..15).contains(&(i % 20)) && (100..300).contains(&i) { ink } else { paper }).collect::<Vec<u8>>(), 20, 20);
        assert_eq!(shade([136, 136, 136, 255], [120, 120, 120, 255]), Ok("M0,0 L99,0 L99,99 L0,99 Z".into()));
        assert_eq!(shade([0, 255, 0, 255], [200, 0, 0, 255]), Ok("M0,0 L99,0 L99,99 L0,99 Z".into()));
        assert_eq!(shade([255, 100, 0, 255], [0, 0, 255, 255]), Ok("M0,0 L99,0 L99,99 L0,99 Z".into()));
        // no more shapes are read than a drawing holds
        let (_, strokes) = parse(&"M0,0 L9,9 ".repeat(40), 20.0, 20.0);
        assert_eq!(strokes.matches('M').count(), MAX_SUBPATHS);
    }

    #[test]
    fn parse_fits_and_reads_back() {
        let box2 = ("M-10,-5 L10,-5 L10,5 L-10,5 Z".to_string(), String::new());
        assert_eq!(parse("M0,0 L10,0 L10,5 L0,5 Z", 20.0, 20.0), box2);
        // no spaces, a space inside a point, a token it cannot read
        assert_eq!(parse("M0,0L10,0L10,5 L 0 , 5 Lx,1 Z", 20.0, 20.0), box2);
        let (solid, strokes) = parse("M0,0 L4,0 L4,4 Z M0,8 L8,8 M2,2 L6,6", 16.0, 16.0);
        assert_eq!((solid.as_str(), strokes.as_str()), ("M-8,-8 L0,-8 L0,0 Z", "M-8,8 L8,8 M-4,-4 L4,4"));
        assert_eq!(parse(&format!("{solid} {strokes}"), 16.0, 16.0), (solid, strokes));
        // a line down is fitted by its length, a point is nothing
        assert_eq!(parse("M3,0 L3,10", 20.0, 40.0), (String::new(), "M0,-20 L0,20".to_string()));
        assert_eq!(parse("M3,3 L3,3", 20.0, 20.0), Default::default());
        assert_eq!(parse("M3,3", 20.0, 20.0), Default::default());
        // a ring of two points is a stroke
        assert_eq!(parse("M0,0 L10,0 Z", 20.0, 20.0), (String::new(), "M-10,0 L10,0".to_string()));
    }

    #[test]
    fn parse_keeps_hostile_input_inert() {
        let long = (0..2000).map(|i| format!("L{},{} ", i % 17, i % 13)).collect::<String>() + &"M5,5 L9,1 ".repeat(30);
        let cases = [
            "<script>alert(1)</script>",
            "M0,0 L10,10\" onload=\"x\" L0,10 Z",
            "M0,0 L1e999,5 L5,5 LNaN,3 Linf,2 L-inf,1 L5,NaN Z",
            "M0,0\u{0}L5,\u{7}5\nL0,5\rZ",
            "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAMLZ==",
            "picture:0123456789abcdef",
            "M1e300,1e300 L-1e300,-1e300 L0,1e300 Z",
            "MMMLLLZZZ,,,  ",
            &long,
        ];
        for d in cases {
            let (solid, strokes) = parse(d, 20.0, 20.0);
            assert!(inert(&solid) && inert(&strokes), "{d:?}: {solid:?} {strokes:?}");
            let all = format!("{solid} {strokes}");
            assert!(all.matches(['M', 'L']).count() <= MAX_POINTS && all.matches('M').count() <= MAX_SUBPATHS);
            for p in all.split(' ').filter_map(|t| t.get(1..)?.split_once(',')) {
                let (x, y): (f64, f64) = (p.0.parse().unwrap(), p.1.parse().unwrap());
                assert!(x.abs() <= 10.0 && y.abs() <= 10.0, "{d:?}");
            }
        }
        assert_eq!(parse(cases[4], 20.0, 20.0), Default::default());
        assert_eq!(parse(cases[5], 20.0, 20.0), Default::default());
        assert_eq!(parse("M0,0 L5,5", f64::NAN, 20.0), Default::default());
        let (_, strokes) = parse(&long, 20.0, 20.0);
        assert_eq!(strokes.matches(['M', 'L']).count(), MAX_POINTS);
    }

    #[test]
    fn import_reads_every_command() {
        let square = Ok("M0,0 L99,0 L99,99 L0,99 Z".to_string());
        for d in [
            "M10 10 H20 V20 L10 20 Z",
            "m10 10 h10 v10 l-10 0 z",
            "M10,10L20,10L20,20L10,20Z",
            "M10 10 20 10 20 20 10 20z",
            "m10 10 10 0 0 10 -10 0z",
            "M1e1 10 H2e1 V2E+1 L10 20 Z",
            "M.5.5 L1.5.5 L1.5 1.5 L.5 1.5Z",
            "M-.5-.5H.5V.5H-.5Z",
            "  M 10 , 10 H 20 V 20 H 10 Z junk",
        ] {
            assert_eq!(import(d), square, "{d}");
        }
        assert_eq!(import("M10 10 h10 v10 h-10 z m20 0 h10 v10 h-10 z"), Ok("M0,33 L33,33 L33,66 L0,66 Z M66,33 L99,33 L99,66 L66,66 Z".into()));
        let same = |a: &str, b: &str| {
            let (a, b) = (import(a).unwrap(), import(b).unwrap());
            assert_eq!(a, b);
            assert!(fits(&a) && a.matches('L').count() > 4, "{a}");
        };
        same("M10 10 C10 40 40 40 40 10", "M10 10 c0 30 30 30 30 0");
        same("M10 10 C10 40 40 40 40 10 S70 -20 70 10", "M10 10 C10 40 40 40 40 10 C40 -20 70 -20 70 10");
        same("M10 10 C10 40 40 40 40 10 s30 -30 30 0", "M10 10 C10 40 40 40 40 10 C40 -20 70 -20 70 10");
        same("M10 10 Q25 40 40 10", "M10 10 q15 30 30 0");
        same("M10 10 Q25 40 40 10 T70 10", "M10 10 Q25 40 40 10 Q55 -20 70 10");
        same("M10 10 Q25 40 40 10 t30 0", "M10 10 Q25 40 40 10 Q55 -20 70 10");
        assert!(import("M0 0 A5 5 0 0 1 10 0").unwrap_err().contains("arcs"));
        assert!(import("M0 0 L5 5 a5 5 0 0 1 10 0").is_err());
    }

    #[test]
    fn import_keeps_the_caps() {
        let ring: String = (0..1000).map(|i| {
            let a = i as f64 / 1000.0 * std::f64::consts::TAU;
            format!("{}{} {} ", if i == 0 { 'M' } else { 'L' }, 50.0 + 40.0 * a.cos(), 50.0 + 40.0 * a.sin())
        }).collect::<String>() + "Z";
        let squares: String = (1..=30).map(|i| format!("M{} 0 h{i} v{i} h-{i} z ", i * 40)).collect();
        for d in [ring, squares.clone()] {
            let out = import(&d).unwrap();
            assert!(fits(&out), "{out}");
            assert!(!parse(&out, 20.0, 20.0).0.is_empty());
        }
        // the largest twelve are kept: the last square fills the height
        let out = import(&squares).unwrap();
        assert_eq!(out.matches('Z').count(), MAX_SUBPATHS);
        assert!(out.ends_with("M93,46 L99,46 L99,53 L93,53 Z"), "{out}");
        for d in ["", "<svg onload=x>", "M0 0 L1e999 5", "M5 5", "M5 5 L5 5 z", &"x".repeat(MAX_IMPORT + 1), &"M0 0 l1 1 ".repeat(15000)] {
            if let Ok(out) = import(d) {
                assert!(fits(&out), "{out}");
            }
        }
        assert!(import("M0 0 L1e999 5").is_err() && import("").is_err());
    }

    /// A picture `w` by `h`, black where `f` says and white elsewhere.
    fn pic(w: usize, h: usize, f: impl Fn(usize, usize) -> bool) -> Vec<u8> {
        (0..w * h).flat_map(|i| if f(i % w, i / w) { [0, 0, 0, 255] } else { [255, 255, 255, 255] }).collect()
    }

    #[test]
    fn trace_follows_outlines() {
        let square = pic(20, 20, |x, y| (5..15).contains(&x) && (5..15).contains(&y));
        assert_eq!(trace(&square, 20, 20), Ok("M0,0 L99,0 L99,99 L0,99 Z".into()));
        let ring = pic(20, 20, |x, y| (4..16).contains(&x) && (4..16).contains(&y) && !((8..12).contains(&x) && (8..12).contains(&y)));
        assert_eq!(trace(&ring, 20, 20), Ok("M0,0 L99,0 L99,99 L0,99 Z M33,33 L33,66 L66,66 L66,33 Z".into()));
        let tee = pic(20, 20, |x, y| (2..18).contains(&x) && (2..6).contains(&y) || (8..12).contains(&x) && (6..18).contains(&y));
        let out = trace(&tee, 20, 20).unwrap();
        assert!(fits(&out) && out.matches('L').count() == 7 && out.matches('Z').count() == 1, "{out}");
        // two squares that meet at a corner stay two; see-through counts as light
        let two = pic(4, 4, |x, y| x < 2 && y < 2 || x >= 2 && y >= 2);
        assert_eq!(trace(&two, 4, 4).unwrap().matches('Z').count(), 2);
        assert!(trace(&[0, 0, 0, 0, 255, 255, 255, 255], 2, 1).is_err());
        assert!(trace(&pic(5, 5, |_, _| false), 5, 5).is_err());
        assert!(trace(&pic(5, 5, |_, _| true), 5, 5).is_err());
        assert!(trace(&[1, 2, 3], 1, 1).is_err());
        assert!(trace(&[], usize::MAX, 2).is_err());
        assert!(trace(&[], 0, 0).is_err());
    }

    #[test]
    fn trace_keeps_the_caps() {
        // a disc with a hole, letters of noise round it
        let mut seed = 7u32;
        let noise: Vec<bool> = (0..300 * 300).map(|_| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            seed >> 16 & 7 == 0
        }).collect();
        let disc = |x: usize, y: usize| {
            let r = (x as f64 - 150.0).hypot(y as f64 - 150.0);
            (40.0..120.0).contains(&r) || noise[y * 300 + x] && r > 130.0
        };
        let t = std::time::Instant::now();
        let out = trace(&pic(300, 300, disc), 300, 300).unwrap();
        eprintln!("trace 300 x 300: {:?}", t.elapsed());
        assert!(fits(&out), "{out}");
        assert!(!parse(&out, 20.0, 20.0).0.is_empty());
    }
}
