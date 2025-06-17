//! Patterns as DXF release 12, the version every cutting table still reads.
//!
//! The outline goes on layer CUT as a closed polyline, and each kind of
//! marked line on a layer of its own so the table can scribe, punch or skip
//! it. Units are millimetres.

use crate::pattern::{LineKind, Pattern};
use crate::svg::num;
use crate::units::Unit;
use std::fmt::Write;

/// The layers, with the colour number each is drawn in.
pub const LAYERS: [(&str, u8); 5] = [
    ("CUT", 7),
    ("BEND", 1),
    ("MARK", 5),
    ("SEAM", 3),
    ("TEXT", 2),
];

fn layer(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Bend => "BEND",
        LineKind::Mark => "MARK",
        LineKind::Seam => "SEAM",
        LineKind::Cut => "CUT",
    }
}

struct Out {
    text: String,
    /// Drawing units in a millimetre.
    scale: f64,
}

impl Out {
    fn pair(&mut self, code: u16, value: impl std::fmt::Display) {
        let _ = writeln!(self.text, "{code:>3}\n{value}");
    }

    fn len(&self, mm: f64) -> String {
        num(mm * self.scale)
    }

    fn polyline(&mut self, layer: &str, points: &[crate::geom::P2], closed: bool) {
        self.pair(0, "POLYLINE");
        self.pair(8, layer);
        self.pair(66, 1);
        self.pair(70, u8::from(closed));
        for p in points {
            self.pair(0, "VERTEX");
            self.pair(8, layer);
            let (x, y) = (self.len(p.x), self.len(p.y));
            self.pair(10, x);
            self.pair(20, y);
        }
        self.pair(0, "SEQEND");
        self.pair(8, layer);
    }
}

/// One pattern alone in a drawing, in millimetres.
pub fn pattern(p: &Pattern) -> String {
    page(&[p])
}

/// Several patterns, already placed, in one drawing, in millimetres.
pub fn page(patterns: &[&Pattern]) -> String {
    page_in(patterns, Unit::Mm)
}

/// Several patterns in one drawing in `unit`, so a table set up in inches
/// reads the sizes it expects.
pub fn page_in(patterns: &[&Pattern], unit: Unit) -> String {
    let mut o = Out {
        text: String::new(),
        scale: 1.0 / unit.scale(),
    };
    o.pair(999, crate::GENERATOR);
    o.pair(0, "SECTION");
    o.pair(2, "HEADER");
    o.pair(9, "$ACADVER");
    o.pair(1, "AC1009");
    o.pair(9, "$INSUNITS");
    o.pair(
        70,
        match unit {
            Unit::Mm => 4,
            Unit::Inch => 1,
        },
    );
    o.pair(0, "ENDSEC");
    o.pair(0, "SECTION");
    o.pair(2, "TABLES");
    o.pair(0, "TABLE");
    o.pair(2, "LAYER");
    o.pair(70, LAYERS.len());
    for (name, colour) in LAYERS {
        o.pair(0, "LAYER");
        o.pair(2, name);
        o.pair(70, 0);
        o.pair(62, colour);
        o.pair(6, "CONTINUOUS");
    }
    o.pair(0, "ENDTAB");
    o.pair(0, "ENDSEC");
    o.pair(0, "SECTION");
    o.pair(2, "ENTITIES");
    for p in patterns {
        o.polyline("CUT", &p.outline, true);
        for h in &p.holes {
            o.polyline("CUT", h, true);
        }
        for l in &p.lines {
            o.polyline(layer(l.kind), &l.points, false);
        }
        for l in &p.labels {
            o.pair(0, "TEXT");
            o.pair(8, "TEXT");
            let (x, y) = (o.len(l.at.x), o.len(l.at.y));
            o.pair(10, &x);
            o.pair(20, &y);
            let h = o.len(5.0);
            o.pair(40, h);
            // DXF text runs to the end of its line, so a label keeps to one.
            o.pair(1, l.text.replace(['\n', '\r'], " "));
            o.pair(72, 1);
            o.pair(11, x);
            o.pair(21, y);
        }
    }
    o.pair(0, "ENDSEC");
    o.pair(0, "EOF");
    o.text
}

/// Read a DXF back as its group code and value pairs, for checking a drawing.
pub fn pairs(text: &str) -> Vec<(u16, String)> {
    let lines: Vec<&str> = text.lines().collect();
    lines
        .chunks(2)
        .filter_map(|c| match c {
            [code, value] => code.trim().parse().ok().map(|n| (n, value.to_string())),
            _ => None,
        })
        .collect()
}
