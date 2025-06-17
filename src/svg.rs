//! Patterns drawn full size as SVG, one user unit to the millimetre.
//!
//! The sheet's y axis points up and SVG's points down, so every y is turned
//! over against the top of the drawing. A print at 100% can be checked with a
//! rule against the dimensions written on it.

use crate::geom::{p2, Bounds, P2};
use crate::pattern::{LineKind, Pattern};
use crate::units::{shop_length, Unit};
use std::fmt::Write;

/// Space left round a drawing, in millimetres.
pub const MARGIN: f64 = 10.0;

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

/// A number short enough for a drawing: three decimals, trailing zeros off.
pub fn num(v: f64) -> String {
    let mut s = format!("{v:.3}");
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    if s == "-0" {
        s = "0".into();
    }
    s
}

struct Frame {
    top: f64,
    left: f64,
}

impl Frame {
    fn point(&self, p: P2) -> String {
        format!("{},{}", num(p.x - self.left), num(self.top - p.y))
    }

    fn points(&self, pts: &[P2]) -> String {
        pts.iter()
            .map(|&p| self.point(p))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn style(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Bend => r##"stroke="#c0392b" stroke-dasharray="6 3""##,
        LineKind::Mark => r##"stroke="#2471a3" stroke-width="0.25""##,
        LineKind::Seam => r##"stroke="#1e8449" stroke-dasharray="2 2""##,
        LineKind::Cut => r##"stroke="black" stroke-width="0.5""##,
    }
}

/// Draw one pattern on a page just big enough for it.
pub fn pattern(p: &Pattern) -> String {
    let b = p.bounds();
    page(&[p], b)
}

/// Space kept below and to the left of a drawing for its dimensions.
pub const DIMENSION_SPACE: f64 = 20.0;

/// How the overall sizes are written on a dimensioned drawing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dimensions {
    pub unit: Unit,
    pub fractions: Option<u32>,
}

/// Draw one pattern with its overall width below it and height to its left.
pub fn dimensioned(p: &Pattern, d: Dimensions) -> String {
    draw(&[p], p.bounds(), Some(d), &[])
}

/// Height given to each line of a title block.
pub const TITLE_LINE: f64 = 6.0;

/// One pattern as a shop drawing: dimensions if asked for, and a title block
/// of `title` lines above it saying what it is and how many to cut.
pub fn shop_drawing(p: &Pattern, dims: Option<Dimensions>, title: &[String]) -> String {
    draw(&[p], p.bounds(), dims, title)
}

/// Draw several patterns, already placed, on one page.
pub fn page(patterns: &[&Pattern], area: Bounds) -> String {
    draw(patterns, area, None, &[])
}

fn draw(patterns: &[&Pattern], area: Bounds, dims: Option<Dimensions>, title: &[String]) -> String {
    let pad = if dims.is_some() { DIMENSION_SPACE } else { 0.0 };
    let head = TITLE_LINE * title.len() as f64;
    let w = area.width() + 2.0 * MARGIN + pad;
    let h = area.height() + 2.0 * MARGIN + pad + head;
    let f = Frame {
        top: area.max.y + MARGIN + head,
        left: area.min.x - MARGIN - pad,
    };
    let mut s = String::new();
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}mm" height="{h}mm" viewBox="0 0 {w} {h}">"#,
        w = num(w),
        h = num(h)
    );
    let _ = writeln!(s, "<desc>drawn by {}</desc>", crate::GENERATOR);
    for p in patterns {
        let _ = writeln!(s, r#"<g id="{}">"#, escape(&p.name));
        let _ = writeln!(
            s,
            r#"  <polygon points="{}" fill="none" stroke="black" stroke-width="0.5"/>"#,
            f.points(&p.outline)
        );
        for h in &p.holes {
            let _ = writeln!(
                s,
                r#"  <polygon class="hole" points="{}" fill="none" stroke="black" stroke-width="0.5"/>"#,
                f.points(h)
            );
        }
        for l in &p.lines {
            let _ = writeln!(
                s,
                r#"  <polyline class="{}" points="{}" fill="none" {}/>"#,
                l.kind.name(),
                f.points(&l.points),
                style(l.kind)
            );
        }
        for l in &p.labels {
            let at = f.point(l.at);
            let (x, y) = at.split_once(',').expect("point has a comma");
            let _ = writeln!(
                s,
                r#"  <text x="{x}" y="{y}" font-family="sans-serif" font-size="5" text-anchor="middle">{}</text>"#,
                escape(&l.text)
            );
        }
        let _ = writeln!(s, "</g>");
    }
    if let Some(d) = dims {
        dimension_lines(&mut s, &f, area, d);
    }
    if !title.is_empty() {
        let _ = writeln!(s, r#"<g class="title">"#);
        for (i, line) in title.iter().enumerate() {
            let size = if i == 0 { 5 } else { 4 };
            let _ = writeln!(
                s,
                r#"  <text x="{}" y="{}" font-family="sans-serif" font-size="{size}">{}</text>"#,
                num(MARGIN),
                num(MARGIN / 2.0 + TITLE_LINE * (i as f64 + 0.7)),
                escape(line)
            );
        }
        let _ = writeln!(s, "</g>");
    }
    s.push_str("</svg>\n");
    s
}

fn dimension_lines(s: &mut String, f: &Frame, area: Bounds, d: Dimensions) {
    let size = |v: f64| {
        let text = shop_length(v, d.unit, 1, d.fractions);
        format!("{text} {}", d.unit.name())
    };
    let style = r##"stroke="#555" stroke-width="0.25""##;
    let _ = writeln!(s, r#"<g class="dimensions">"#);
    // Width, along the bottom.
    let y = area.min.y - 0.6 * DIMENSION_SPACE;
    let (a, b) = (p2(area.min.x, y), p2(area.max.x, y));
    let _ = writeln!(
        s,
        r#"  <polyline points="{}" fill="none" {style}/>"#,
        f.points(&[a, b])
    );
    for end in [a, b] {
        let tick = [end + p2(0.0, -2.0), end + p2(0.0, 2.0)];
        let _ = writeln!(
            s,
            r#"  <polyline points="{}" fill="none" {style}/>"#,
            f.points(&tick)
        );
    }
    let at = f.point(p2(area.center().x, y - 5.0));
    let (x, yy) = at.split_once(',').expect("point has a comma");
    let _ = writeln!(
        s,
        r#"  <text x="{x}" y="{yy}" font-family="sans-serif" font-size="4" text-anchor="middle">{}</text>"#,
        escape(&size(area.width()))
    );
    // Height, up the left side, the text turned to read from below.
    let x0 = area.min.x - 0.6 * DIMENSION_SPACE;
    let (a, b) = (p2(x0, area.min.y), p2(x0, area.max.y));
    let _ = writeln!(
        s,
        r#"  <polyline points="{}" fill="none" {style}/>"#,
        f.points(&[a, b])
    );
    for end in [a, b] {
        let tick = [end + p2(-2.0, 0.0), end + p2(2.0, 0.0)];
        let _ = writeln!(
            s,
            r#"  <polyline points="{}" fill="none" {style}/>"#,
            f.points(&tick)
        );
    }
    let at = f.point(p2(x0 - 3.0, area.center().y));
    let (x, yy) = at.split_once(',').expect("point has a comma");
    let _ = writeln!(
        s,
        r#"  <text x="{x}" y="{yy}" font-family="sans-serif" font-size="4" text-anchor="middle" transform="rotate(-90 {x} {yy})">{}</text>"#,
        escape(&size(area.height()))
    );
    let _ = writeln!(s, "</g>");
}
