//! A flat pattern: the outline to cut and the lines to mark on it.

use crate::geom::{p2, perimeter, signed_area, Bounds, P2};

/// What a line drawn inside the outline is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    /// Bend here on the brake or the folder.
    Bend,
    /// A layout line to scribe: a triangulation line or a station mark.
    Mark,
    /// The edge of a seam allowance, the true line of the part.
    Seam,
}

impl LineKind {
    pub fn name(self) -> &'static str {
        match self {
            LineKind::Bend => "bend",
            LineKind::Mark => "mark",
            LineKind::Seam => "seam",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub kind: LineKind,
    pub points: Vec<P2>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub at: P2,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pattern {
    pub name: String,
    /// The closed cut line, anticlockwise.
    pub outline: Vec<P2>,
    pub lines: Vec<Line>,
    pub labels: Vec<Label>,
}

impl Pattern {
    /// A pattern from a cut line, turned anticlockwise if it was given the other way.
    pub fn new(name: impl Into<String>, mut outline: Vec<P2>) -> Pattern {
        if signed_area(&outline) < 0.0 {
            outline.reverse();
        }
        Pattern {
            name: name.into(),
            outline,
            lines: Vec::new(),
            labels: Vec::new(),
        }
    }

    /// A plain rectangle with its corner at the origin.
    pub fn rectangle(name: impl Into<String>, width: f64, height: f64) -> Pattern {
        Pattern::new(
            name,
            vec![
                p2(0.0, 0.0),
                p2(width, 0.0),
                p2(width, height),
                p2(0.0, height),
            ],
        )
    }

    pub fn line(&mut self, kind: LineKind, points: Vec<P2>) {
        self.lines.push(Line { kind, points });
    }

    pub fn label(&mut self, at: P2, text: impl Into<String>) {
        self.labels.push(Label {
            at,
            text: text.into(),
        });
    }

    /// The area of sheet the pattern takes, in square millimetres.
    pub fn area(&self) -> f64 {
        signed_area(&self.outline).abs()
    }

    /// The length of cut around the outline.
    pub fn cut_length(&self) -> f64 {
        perimeter(&self.outline)
    }

    pub fn bounds(&self) -> Bounds {
        Bounds::of(&self.outline).unwrap_or(Bounds {
            min: P2::default(),
            max: P2::default(),
        })
    }

    /// Apply a change to every point of the pattern.
    pub fn map(&mut self, f: impl Fn(P2) -> P2) {
        for p in &mut self.outline {
            *p = f(*p);
        }
        for l in &mut self.lines {
            for p in &mut l.points {
                *p = f(*p);
            }
        }
        for l in &mut self.labels {
            l.at = f(l.at);
        }
    }

    pub fn translate(&mut self, by: P2) {
        self.map(|p| p + by);
    }

    /// Turn the pattern anticlockwise about the origin.
    pub fn rotate(&mut self, deg: f64) {
        self.map(|p| p.rotate(deg));
    }

    /// Move the pattern so the corner of its bounds sits at the origin.
    pub fn to_origin(&mut self) {
        let b = self.bounds();
        self.translate(-b.min);
    }

    /// Mirror the pattern left to right, for the other hand of a part.
    pub fn mirror(&mut self) {
        self.map(|p| p2(-p.x, p.y));
        self.outline.reverse();
        self.to_origin();
    }
}
