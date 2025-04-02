//! Allowances for seams and edges.
//!
//! A pattern laid out to the true line of the part has nothing to join with.
//! Each kind of seam takes its own extra metal on one or both of the edges it
//! joins: a grooved seam three lock widths, half on each edge; a Pittsburgh
//! lock a deep pocket on one edge and a single flange on the other; a wired
//! edge two and a half times the wire to wrap round it.

use crate::error::{Error, Result};
use crate::geom::{p2, P2};
use crate::pattern::{LineKind, Pattern};
use crate::units::{parse_length, Unit};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Seam {
    /// One edge laps over the other and is riveted, screwed or soldered.
    Lap { width: f64 },
    /// Both edges hooked, locked and flattened: the lock is `width` wide.
    Grooved { width: f64 },
    /// A pocket folded on the first edge takes a flange on the second.
    Pittsburgh { depth: f64 },
    /// The first edge folds over the upstand of the second.
    Standing { width: f64 },
    /// An edge folded back flat on itself.
    Hem { width: f64 },
    /// An edge folded flat twice.
    DoubleHem { width: f64 },
    /// An edge rolled round a wire of this diameter.
    Wired { wire: f64 },
    /// An edge turned up square.
    Flange { width: f64 },
}

impl Seam {
    /// Read `"pittsburgh 5/16in"`, `"grooved 6"` or `"wired 3mm"`; a bare
    /// number is taken in `unit`.
    pub fn parse(text: &str, unit: Unit) -> Result<Seam> {
        let t = text.trim();
        let (kind, size) = t
            .split_once(char::is_whitespace)
            .ok_or_else(|| Error::invalid("seam", format!("{t:?} needs a kind and a size")))?;
        let v = parse_length(size, unit)?;
        if v.is_nan() || v <= 0.0 {
            return Err(Error::invalid(
                "seam",
                format!("{t:?} needs a size above zero"),
            ));
        }
        Ok(match kind.to_ascii_lowercase().as_str() {
            "lap" => Seam::Lap { width: v },
            "grooved" | "groove" => Seam::Grooved { width: v },
            "pittsburgh" => Seam::Pittsburgh { depth: v },
            "standing" => Seam::Standing { width: v },
            "hem" => Seam::Hem { width: v },
            "double-hem" => Seam::DoubleHem { width: v },
            "wired" | "wire" => Seam::Wired { wire: v },
            "flange" => Seam::Flange { width: v },
            other => return Err(Error::parse("seam", other)),
        })
    }

    pub fn name(&self) -> &'static str {
        match self {
            Seam::Lap { .. } => "lap",
            Seam::Grooved { .. } => "grooved",
            Seam::Pittsburgh { .. } => "pittsburgh",
            Seam::Standing { .. } => "standing",
            Seam::Hem { .. } => "hem",
            Seam::DoubleHem { .. } => "double-hem",
            Seam::Wired { .. } => "wired",
            Seam::Flange { .. } => "flange",
        }
    }

    /// The metal to add to the first edge and to the second edge of the joint.
    /// An edge finish such as a hem has nothing on a second edge.
    pub fn allowances(&self) -> (f64, f64) {
        match *self {
            Seam::Lap { width } => (width, 0.0),
            Seam::Grooved { width } => (1.5 * width, 1.5 * width),
            // A pocket of depth d folds three thicknesses deep with a sixteenth
            // of an inch to close it: 1 in for the common 5/16 in lock.
            Seam::Pittsburgh { depth } => (3.0 * depth + 1.5875, depth),
            Seam::Standing { width } => (2.0 * width, width),
            Seam::Hem { width } | Seam::Flange { width } => (width, 0.0),
            Seam::DoubleHem { width } => (2.0 * width, 0.0),
            Seam::Wired { wire } => (2.5 * wire, 0.0),
        }
    }
}

/// The points of a chain moved `d` to its right, which is outward for a
/// stretch of an anticlockwise outline. Corners are mitred so the offset
/// stays `d` from both sides, up to twice that at sharp turns.
pub fn offset_chain(points: &[P2], d: f64) -> Vec<P2> {
    let n = points.len();
    let normal = |a: P2, b: P2| {
        let u = (b - a).unit();
        p2(u.y, -u.x)
    };
    (0..n)
        .map(|i| {
            let before = (i > 0).then(|| normal(points[i - 1], points[i]));
            let after = (i + 1 < n).then(|| normal(points[i], points[i + 1]));
            let dir = match (before, after) {
                (Some(a), Some(b)) => {
                    let m = (a + b).unit();
                    let c = m.dot(a).max(0.5);
                    m * (1.0 / c)
                }
                (Some(a), None) | (None, Some(a)) => a,
                (None, None) => P2::default(),
            };
            points[i] + dir * d
        })
        .collect()
}

/// Add `d` of metal outside a named edge. The edge's old line stays on the
/// pattern as a seam line, and the edge moves out to the new cut.
pub fn extend_edge(p: &mut Pattern, edge: &str, d: f64) -> Result<()> {
    let (_, points) = p
        .edge_points(edge)
        .ok_or_else(|| Error::invalid("seam", format!("{} has no edge {edge:?}", p.name)))?;
    if d == 0.0 {
        return Ok(());
    }
    let moved = offset_chain(&points, d);
    let mut chain = vec![points[0]];
    chain.extend(moved.iter().copied());
    chain.push(points[points.len() - 1]);
    p.replace_edge(edge, chain);
    if let Some(e) = p.edges.iter_mut().find(|e| e.name == edge) {
        e.start = moved[0];
        e.end = moved[moved.len() - 1];
    }
    p.line(LineKind::Seam, points);
    Ok(())
}

/// Add a seam joining two edges of a pattern, as the two seam edges of a
/// rolled cylinder.
pub fn join(p: &mut Pattern, seam: Seam, first: &str, second: &str) -> Result<()> {
    let (a, b) = seam.allowances();
    extend_edge(p, first, a)?;
    extend_edge(p, second, b)
}
